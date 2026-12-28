//! What the camp says about the field. Every rumour is a statement
//! about the field as it was made and as it now stands, settled true or
//! false when it is told and never marked as either. The numbers are in
//! `data/rumours.ron`, the odds and prices in `data/camp.ron`, the
//! words in `data/text/rumours.ron`.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::camp::{compass, rumoured, sentence, Rumour, RumourTier, Stage};
use crate::combat::Family;
use crate::data::data;
use crate::entity::StructureKind;
use crate::gen::MoundState;
use crate::geom::GridPos;
use crate::loot::Rank;
use crate::text::{text, FactKind};
use crate::tile::Tile;
use crate::trap::TrapKind;
use crate::travel::Mark;
use crate::world::{Event, World};

/// What a rumour is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Topic {
    /// How a mound stands: sealed, open, buried, dug out, fallen in.
    Mound,
    /// A mound with a stair down into the maze.
    WayIn,
    /// A mound raised for somebody who mattered.
    Rich,
    /// A mound with something walking in it.
    Danger,
    /// What kind of place a district of the maze is.
    Theme,
    /// How one kind of trap gives itself away.
    Tell,
    /// Where one of the other gangs means to dig.
    Rival,
    /// A door that passes for wall.
    Door,
    /// Something hidden under a floor or behind a stone.
    Cache,
    /// Where a piece of note lies.
    Piece,
    /// The answer to a sealed vault.
    Answer,
    /// A piece of the old story.
    Story,
    /// Talk, which is about nothing under the field.
    Talk,
    /// Where one of the camp's own went down.
    Body,
    /// A barrow lord: its name, or what it cannot stand.
    Lord,
}

/// `data/rumours.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RumourRules {
    pub held: (u32, u32, u32),
    pub believes_true: u32,
    pub believes_false: u32,
    pub talk: Vec<(Topic, u32)>,
    pub word: Vec<(Topic, u32)>,
    pub secret: Vec<(Topic, u32)>,
    pub old_hand: Vec<(Topic, u32)>,
    pub tell_bonus: i32,
    pub warned_dread: i32,
    pub heard_days: u32,
    pub standing_silver: u32,
    pub standing_most: i32,
    pub debt_visits: u32,
    pub scarce_free: u32,
    pub scarce_step: u32,
    pub scarce_most: u32,
    pub dear: u32,
    pub cheap: u32,
}

impl RumourRules {
    pub fn parse(source: &str) -> Result<RumourRules, String> {
        let data: RumourRules = ron::from_str(source).map_err(|e| {
            format!(
                "data/rumours.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        for (name, list) in [
            ("talk", &data.talk),
            ("word", &data.word),
            ("secret", &data.secret),
            ("old_hand", &data.old_hand),
        ] {
            if list.is_empty() || list.iter().any(|(_, w)| *w == 0) {
                return Err(format!(
                    "data/rumours.ron: {name} needs topics, each with a weight"
                ));
            }
        }
        if data.believes_true > 100 || data.believes_false > 100 || data.cheap >= 100 {
            return Err("data/rumours.ron: a share is of a hundred".into());
        }
        if data.standing_silver == 0 || data.standing_most < 0 {
            return Err("data/rumours.ron: standing needs silver to a step".into());
        }
        Ok(data)
    }

    /// What a kind of teller talks about.
    pub fn topics(&self, tier: RumourTier) -> &[(Topic, u32)] {
        match tier {
            RumourTier::TavernTalk => &self.talk,
            RumourTier::DiggersWord => &self.word,
            RumourTier::SoldSecret => &self.secret,
            RumourTier::OldHand => &self.old_hand,
        }
    }

    /// How many rumours the old diggers hold on a visit.
    pub fn held_at(&self, stage: Stage) -> u32 {
        match stage {
            Stage::Camp => self.held.0,
            Stage::Palisade => self.held.1,
            Stage::Town => self.held.2,
        }
    }
}

static RULES: OnceLock<RumourRules> = OnceLock::new();

/// The numbers, read once: from the file beside the source in a debug
/// build, and from the copy built in otherwise.
pub fn rules() -> &'static RumourRules {
    RULES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rumours.ron");
        let built_in = include_str!("../../../data/rumours.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(source) => RumourRules::parse(&source),
                Err(e) => Err(format!("data/rumours.ron: {e}")),
            }
        } else {
            RumourRules::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// What rumour has done to the looter's chances in this field. It
/// stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heard {
    /// Kinds of trap whose tell the looter was truly told.
    pub tells: Vec<TrapKind>,
    /// Creatures the looter was truly warned of.
    pub warned: Vec<ActorKind>,
    /// Mounds a sold secret was about, and the day it was sold: the
    /// other gangs hear the same.
    pub sold: Vec<(usize, u32)>,
}

/// Something to be said, before it is said.
struct Told {
    text: String,
    /// The mound it is about, or `NOWHERE`.
    mound: usize,
    /// Where it pins the map, and what the pin says.
    pin: Option<(GridPos, String)>,
}

/// The mound of a rumour that is about no mound.
pub const NOWHERE: usize = usize::MAX;

const CRYPTS: usize = 1;
const MAZE: usize = 2;

impl World {
    fn pick<T: Copy>(&mut self, from: &[T]) -> Option<T> {
        (!from.is_empty()).then(|| self.play_rng.choose(from))
    }

    /// A line of the rumour file about a kind of fact, with every slot
    /// in `needs` in it.
    fn rumour_line(&mut self, kind: FactKind, needs: &[&str]) -> Option<String> {
        let lines: Vec<&'static str> = text()
            .rumour_facts
            .iter()
            .filter(|(k, t)| *k == kind && needs.iter().all(|n| t.contains(n)))
            .map(|(_, t)| t.as_str())
            .collect();
        self.pick(&lines).map(str::to_string)
    }

    /// How a mound is named by one who tells for this price.
    fn told_place(&self, m: usize, tier: RumourTier) -> String {
        if tier == RumourTier::TavernTalk {
            let pos = self.mounds[m].0;
            let from = self.camp.trailhead.unwrap_or(GridPos::new(0, 0, 0));
            crate::country::words()
                .bearing
                .replace("{direction}", compass(pos.x - from.x, pos.y - from.y))
        } else {
            self.mound_place(m)
        }
    }

    /// The mound whose crypt a place under the field belongs to.
    fn mound_of(&self, at: GridPos) -> Option<usize> {
        if at.level > CRYPTS && !self.is_lower_cairn_level(at.level) {
            return None;
        }
        let zone = self.zone_at(at);
        if zone == 0 {
            return None;
        }
        (0..self.mounds.len()).find(|m| self.zone_at(self.mounds[*m].0) == zone)
    }

    /// A place under the field as the camp would name it: a mound, or a
    /// district of the maze.
    pub(crate) fn place_said(&self, at: GridPos) -> Option<String> {
        // A door stands in a wall, which is nobody's: the ground beside
        // it says whose it is.
        let around = std::iter::once(at).chain(
            crate::geom::Dir8::ALL
                .into_iter()
                .map(|d| at.offset(d.delta().0, d.delta().1)),
        );
        for p in around {
            if let Some(m) = self.mound_of(p) {
                return Some(self.mound_place(m));
            }
            if let Some(d) = self.district_at(p) {
                return Some(d.name.clone());
            }
        }
        None
    }

    /// The mounds with a stair down to the maze in their crypt, each
    /// with the stair.
    pub(crate) fn ways_down(&self) -> Vec<(usize, GridPos)> {
        let mut out: Vec<(usize, GridPos)> = Vec::new();
        if self.districts.is_empty() {
            return out;
        }
        let Some(level) = self.levels.get(CRYPTS) else {
            return out;
        };
        for y in 0..level.height {
            for x in 0..level.width {
                if level.tile(x, y) != Tile::StairsDown {
                    continue;
                }
                let at = GridPos::new(CRYPTS, x, y);
                if let Some(m) = self.mound_of(at) {
                    if !out.iter().any(|(n, _)| *n == m) {
                        out.push((m, at));
                    }
                }
            }
        }
        out
    }

    /// What walks in each mound's crypt: the mound, and the first kind
    /// found there.
    fn kept_mounds(&self) -> Vec<(usize, ActorKind)> {
        let mut out: Vec<(usize, ActorKind)> = Vec::new();
        for (_, a) in self.actors() {
            if !a.alive || a.pos.level != CRYPTS {
                continue;
            }
            let dead = a
                .kind
                .stats()
                .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit));
            if !dead {
                continue;
            }
            if let Some(m) = self.mound_of(a.pos) {
                if !out.iter().any(|(n, _)| *n == m) {
                    out.push((m, a.kind));
                }
            }
        }
        out
    }

    fn told_of(&self, topic: Topic, m: usize) -> bool {
        self.camp
            .rumours
            .iter()
            .any(|r| r.topic == topic && r.mound == m)
    }

    fn pinned(&self, at: GridPos) -> bool {
        self.marks.iter().any(|k| !k.chalk && k.pos == at)
    }

    /// Whether there is a secret left worth a secret's price.
    pub fn has_secret(&self) -> bool {
        self.ways_down()
            .iter()
            .any(|(m, _)| !self.told_of(Topic::WayIn, *m))
            || self.pieces_lying().next().is_some()
            || self.open_answers().next().is_some()
    }

    /// Pieces of note that lie where they were laid, with the place.
    fn pieces_lying(&self) -> impl Iterator<Item = GridPos> + '_ {
        self.origins
            .iter()
            .filter(|o| o.wanted.is_none() && !self.pinned(o.tomb))
            .map(|o| o.tomb)
    }

    /// Vaults whose answer the looter has not got.
    fn open_answers(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.puzzles.len()).filter(|n| {
            let p = &self.puzzles[*n];
            !p.solved && !p.forced && !p.known
        })
    }

    /// The camp says something. Whether it is so is settled now and
    /// never told.
    pub(crate) fn rumour(&mut self, tier: RumourTier, events: &mut Vec<Event>) {
        self.rumour_from("The old diggers", tier, events);
    }

    /// As [`World::rumour`], from a teller with a name.
    pub(crate) fn rumour_from(&mut self, teller: &str, tier: RumourTier, events: &mut Vec<Event>) {
        if self.mounds.is_empty() {
            return;
        }
        // One time in three the talk is of a lord, while there is one
        // they have not told all of.
        if matches!(tier, RumourTier::TavernTalk | RumourTier::DiggersWord)
            && self.lord_rumour(tier, events)
        {
            return;
        }
        let row = &data().camp.rumours[tier as usize];
        let truth = self.play_rng.range(1, 20) as u32 <= row.truth;
        // Topics in the order the dice give them, until the field has
        // something to say on one.
        let mut pool: Vec<(Topic, u32)> = rules().topics(tier).to_vec();
        let mut said = None;
        while !pool.is_empty() {
            let all: u32 = pool.iter().map(|(_, w)| *w).sum();
            let mut roll = self.play_rng.below_incl(all - 1);
            let mut n = 0;
            while roll >= pool[n].1 {
                roll -= pool[n].1;
                n += 1;
            }
            let (topic, _) = pool.remove(n);
            if let Some(told) = self.tell(topic, tier, truth, events) {
                said = Some((topic, told));
                break;
            }
        }
        let (topic, told) = match said {
            Some(s) => s,
            None => match self.tell(Topic::Mound, tier, truth, events) {
                Some(t) => (Topic::Mound, t),
                None => return,
            },
        };
        let line = sentence(&told.text);
        events.push(Event::Message(format!("{teller}: \"{line}\"")));
        if let Some((at, pin)) = told.pin {
            self.marks.retain(|k| k.chalk || k.pos != at);
            self.marks.push(Mark {
                pos: at,
                chalk: false,
                text: pin,
            });
        }
        // Talk and the old story are what they are.
        let truth = truth || matches!(topic, Topic::Talk | Topic::Story);
        self.camp.rumours.push(Rumour {
            text: line,
            mound: told.mound,
            tier,
            day: self.day(),
            truth,
            topic,
            believed: None,
        });
    }

    /// One topic, told true or false. `None` where the field has
    /// nothing to say on it.
    fn tell(
        &mut self,
        topic: Topic,
        tier: RumourTier,
        truth: bool,
        events: &mut Vec<Event>,
    ) -> Option<Told> {
        match topic {
            Topic::Mound => {
                // One they have not spoken of, if there is one.
                let fresh: Vec<usize> = (0..self.mounds.len())
                    .filter(|i| !self.camp.rumours.iter().any(|r| r.mound == *i))
                    .collect();
                let all: Vec<usize> = (0..self.mounds.len()).collect();
                let m = self.pick(if fresh.is_empty() { &all } else { &fresh })?;
                let (pos, state) = self.mounds[m];
                let told = if truth {
                    state
                } else {
                    let others: Vec<MoundState> = MoundState::ALL
                        .into_iter()
                        .filter(|s| *s != state)
                        .collect();
                    self.play_rng.choose(&others)
                };
                let line = self.rumour_line(FactKind::MoundState, &[])?;
                Some(Told {
                    text: line
                        .replace("{mound}", &self.told_place(m, tier))
                        .replace("{state}", rumoured(told)),
                    mound: m,
                    pin: Some((pos, format!("Said to be {}", rumoured(told)))),
                })
            }
            Topic::WayIn => {
                let ways: Vec<usize> = self.ways_down().into_iter().map(|(m, _)| m).collect();
                if ways.is_empty() {
                    return None;
                }
                let pool: Vec<usize> = (0..self.mounds.len())
                    .filter(|m| ways.contains(m) == truth && !self.told_of(Topic::WayIn, *m))
                    .collect();
                let m = self.pick(&pool)?;
                let line = self.rumour_line(FactKind::MoundEntrance, &[])?;
                Some(Told {
                    text: line.replace("{mound}", &self.told_place(m, tier)),
                    mound: m,
                    pin: Some((self.mounds[m].0, "A way down to the maze, they say".into())),
                })
            }
            Topic::Rich => {
                if self.mound_info.len() != self.mounds.len() {
                    return None;
                }
                let open: Vec<usize> = (0..self.mounds.len())
                    .filter(|m| self.mounds[*m].1 != MoundState::Plundered)
                    .filter(|m| !self.told_of(Topic::Rich, *m))
                    .filter(|&m| {
                        use crate::burials::Wealth;
                        match self.burial_profile_at(self.mounds[m].0).map(|p| p.wealth) {
                            Some(Wealth::Meagre) => !truth,
                            Some(Wealth::Rich) => truth,
                            _ => true,
                        }
                    })
                    .collect();
                let best = open.iter().map(|m| self.mound_info[*m].rank).max()?;
                let pool: Vec<usize> = open
                    .into_iter()
                    .filter(|m| {
                        let rank = self.mound_info[*m].rank;
                        if truth {
                            rank == best && rank >= Rank::Warrior
                        } else {
                            rank <= Rank::Freeholder
                        }
                    })
                    .collect();
                let m = self.pick(&pool)?;
                let line = self.rumour_line(FactKind::MoundRich, &[])?;
                Some(Told {
                    text: line.replace("{mound}", &self.told_place(m, tier)),
                    mound: m,
                    pin: Some((self.mounds[m].0, "A rich burial, they say".into())),
                })
            }
            Topic::Danger => {
                let kept = self.kept_mounds();
                if kept.is_empty() {
                    return None;
                }
                let pool: Vec<usize> = (0..self.mounds.len())
                    .filter(|m| kept.iter().any(|(k, _)| k == m) == truth)
                    .filter(|m| self.mounds[*m].1 != MoundState::Plundered)
                    .filter(|m| !self.told_of(Topic::Danger, *m))
                    .collect();
                let m = self.pick(&pool)?;
                let kind = if truth {
                    kept.iter().find(|(k, _)| *k == m).map(|(_, kind)| *kind)?
                } else {
                    let kinds: Vec<ActorKind> = kept.iter().map(|(_, k)| *k).collect();
                    self.play_rng.choose(&kinds)
                };
                let named = tier != RumourTier::TavernTalk;
                let line = if named {
                    self.rumour_line(FactKind::Danger, &[])?
                } else {
                    self.rumour_line(FactKind::Restless, &[])?
                };
                if named && truth && !self.heard.warned.contains(&kind) {
                    self.heard.warned.push(kind);
                }
                if named {
                    self.page_told(kind, events);
                }
                let name = kind.name();
                let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                };
                Some(Told {
                    text: line
                        .replace("{mound}", &self.told_place(m, tier))
                        .replace("{creature}", &format!("{article} {name}")),
                    mound: m,
                    pin: Some((
                        self.mounds[m].0,
                        if named {
                            format!("Kept by {article} {name}, they say")
                        } else {
                            "Something walks here, they say".into()
                        },
                    )),
                })
            }
            Topic::Theme => {
                let pool: Vec<usize> = (0..self.districts.len())
                    .filter(|d| !self.districts[*d].visited)
                    .collect();
                let d = self.pick(&pool)?;
                let (x, y, w, h) = self.districts[d].rect;
                let level = &self.levels[MAZE.min(self.levels.len() - 1)];
                let (dx, dy) = (x + w / 2 - level.width / 2, y + h / 2 - level.height / 2);
                let theme = self.districts[d].theme as usize;
                let themes = &crate::stamp::content().themes;
                let told = if truth {
                    theme
                } else {
                    let others: Vec<usize> = (0..themes.len()).filter(|t| *t != theme).collect();
                    self.pick(&others)?
                };
                let line = self.rumour_line(FactKind::DistrictTheme, &["{direction}"])?;
                Some(Told {
                    text: line
                        .replace("{direction}", &format!("the {}", compass(dx, dy)))
                        .replace("{district}", &themes[told].name.to_lowercase()),
                    mound: NOWHERE,
                    pin: None,
                })
            }
            Topic::Tell => {
                let live: Vec<usize> = (0..self.traps.len())
                    .filter(|t| {
                        let t = &self.traps[*t];
                        !t.found
                            && !t.disarmed
                            && !t.sprung
                            && t.kind != TrapKind::Ward
                            && t.kind != TrapKind::Cracked
                    })
                    .filter(|t| self.place_said(self.traps[*t].pos).is_some())
                    .collect();
                let t = self.pick(&live)?;
                let place = self.place_said(self.traps[t].pos)?;
                let kind = if truth {
                    self.traps[t].kind
                } else {
                    // A kind nobody ever built into this field.
                    let never: Vec<TrapKind> = TrapKind::ALL
                        .into_iter()
                        .filter(|k| *k != TrapKind::Ward && *k != TrapKind::Water)
                        .filter(|k| !k.is_open_work() && *k != TrapKind::Cracked)
                        .filter(|k| !self.traps.iter().any(|t| t.kind == *k))
                        .collect();
                    self.pick(&never)?
                };
                if self
                    .camp
                    .rumours
                    .iter()
                    .any(|r| r.topic == Topic::Tell && r.text.contains(kind.tell()))
                {
                    return None;
                }
                if truth && !self.heard.tells.contains(&kind) {
                    self.heard.tells.push(kind);
                }
                let line = self.rumour_line(FactKind::Trap, &["{trap}"])?;
                Some(Told {
                    text: line
                        .replace("{place}", &place)
                        .replace("{trap}. ", &format!("{} ", kind.tell()))
                        .replace("{trap}", kind.tell()),
                    mound: NOWHERE,
                    pin: None,
                })
            }
            Topic::Rival => {
                let gangs: Vec<usize> = (0..self.rivals.len())
                    .filter(|r| !self.rivals[*r].lost)
                    .collect();
                let r = self.pick(&gangs)?;
                let aim = self.rival_targets(r).first().copied()?;
                let m = if truth {
                    aim
                } else {
                    let others: Vec<usize> = (0..self.mounds.len())
                        .filter(|m| *m != aim && self.mounds[*m].1 != MoundState::Plundered)
                        .collect();
                    self.pick(&others)?
                };
                let gang = self.rivals[r].name.clone();
                let line = self.rumour_line(FactKind::GangWhereabouts, &["{mound}"])?;
                Some(Told {
                    text: line
                        .replace("{gang}", &gang)
                        .replace("{mound}", &self.told_place(m, tier)),
                    mound: m,
                    pin: Some((self.mounds[m].0, format!("{gang} dig here, they say"))),
                })
            }
            Topic::Door | Topic::Cache => {
                let door = topic == Topic::Door;
                let real: Vec<GridPos> = self
                    .structures()
                    .filter(|(_, s)| {
                        !s.gone
                            && if door {
                                s.kind == StructureKind::SecretDoor && s.hidden
                            } else {
                                s.hidden
                                    && matches!(
                                        s.kind,
                                        StructureKind::Flagstone | StructureKind::Niche
                                    )
                            }
                    })
                    .map(|(_, s)| s.pos)
                    .filter(|p| !self.pinned(*p) && self.place_said(*p).is_some())
                    .collect();
                if real.is_empty() {
                    return None;
                }
                let at = if truth {
                    self.pick(&real)?
                } else {
                    // A room with no such thing in it.
                    let rooms: Vec<GridPos> = self
                        .rooms
                        .iter()
                        .filter(|r| !real.iter().any(|p| r.holds(*p)))
                        .map(|r| {
                            let (x, y, w, h) = r.rect;
                            if door {
                                GridPos::new(r.level as usize, x, y + h / 2)
                            } else {
                                GridPos::new(r.level as usize, x + w / 2, y + h / 2)
                            }
                        })
                        .filter(|p| !self.pinned(*p) && self.place_said(*p).is_some())
                        .collect();
                    self.pick(&rooms)?
                };
                let place = self.place_said(at)?;
                let line = self.rumour_line(
                    if door {
                        FactKind::SecretDoor
                    } else {
                        FactKind::Cache
                    },
                    &[],
                )?;
                Some(Told {
                    text: line.replace("{place}", &place),
                    mound: NOWHERE,
                    pin: Some((
                        at,
                        if door {
                            "A hidden door, they say".into()
                        } else {
                            "Something hidden, they say".into()
                        },
                    )),
                })
            }
            Topic::Piece => {
                let lying: Vec<GridPos> = self
                    .pieces_lying()
                    .filter(|p| self.place_said(*p).is_some())
                    .collect();
                let at = self.pick(&lying)?;
                let place = self.place_said(at)?;
                let mound = self.mound_of(at).unwrap_or(NOWHERE);
                if mound != NOWHERE {
                    let day = self.day();
                    self.heard.sold.push((mound, day));
                }
                let line = self.rumour_line(FactKind::Piece, &[])?;
                Some(Told {
                    text: line.replace("{place}", &place),
                    mound,
                    pin: Some((at, "A piece of note lies here".into())),
                })
            }
            Topic::Answer => {
                let open: Vec<usize> = self
                    .open_answers()
                    .filter(|n| self.place_said(self.puzzles[*n].outside).is_some())
                    .collect();
                let n = self.pick(&open)?;
                let at = self.puzzles[n].outside;
                let place = self.place_said(at)?;
                self.puzzles[n].known = true;
                let line = self.rumour_line(FactKind::Answer, &[])?;
                Some(Told {
                    text: line.replace("{place}", &place),
                    mound: self.mound_of(at).unwrap_or(NOWHERE),
                    pin: Some((at, "A sealed vault. You have its answer".into())),
                })
            }
            Topic::Story => {
                let before = self.lore.journal.len();
                let mut read = Vec::new();
                if !self.find_fragment(false, &mut read) || self.lore.journal.len() == before {
                    return None;
                }
                // The piece itself goes to the log after the telling.
                let piece: Vec<Event> = read.into_iter().skip(1).collect();
                let title = piece
                    .iter()
                    .find_map(|e| match e {
                        Event::Message(m) => m.split('.').next().map(str::to_string),
                        _ => None,
                    })
                    .unwrap_or_default();
                events.extend(piece);
                Some(Told {
                    text: format!(
                        "This came up out of the ground years back and none of us could make it out. Copy it if you like. We call it {title}."
                    ),
                    mound: NOWHERE,
                    pin: None,
                })
            }
            Topic::Talk => {
                let t = text();
                let lines: Vec<&'static str> = t
                    .rumour_idle
                    .iter()
                    .map(String::as_str)
                    .chain(
                        t.rumour_story
                            .iter()
                            .filter(|(act, _)| *act <= self.story_act())
                            .map(|(_, s)| s.as_str()),
                    )
                    .collect();
                let fresh: Vec<&'static str> = lines
                    .iter()
                    .copied()
                    .filter(|l| !self.camp.rumours.iter().any(|r| r.text == sentence(l)))
                    .collect();
                let line = self.pick(if fresh.is_empty() { &lines } else { &fresh })?;
                Some(Told {
                    text: line.to_string(),
                    mound: NOWHERE,
                    pin: None,
                })
            }
            // Asked after by name, and told by the lords' own code.
            Topic::Body | Topic::Lord => None,
        }
    }

    /// Whether the last thing told was believed by whoever told it, as
    /// far as the looter can read a face: Empathy at Standard.
    pub(crate) fn read_the_teller(&mut self, events: &mut Vec<Event>) {
        let Some(n) = self.camp.rumours.len().checked_sub(1) else {
            return;
        };
        if matches!(self.camp.rumours[n].topic, Topic::Talk | Topic::Story) {
            return;
        }
        let d = rules();
        let believes = self.play_rng.percent(if self.camp.rumours[n].truth {
            d.believes_true
        } else {
            d.believes_false
        });
        let character = self.player().character.clone();
        let result = crate::check::check(
            &mut self.play_rng,
            &character,
            crate::rules::Skill::Empathy,
            crate::check::Difficulty::Standard,
            Vec::new(),
        );
        let read = result.success;
        events.push(Event::Check(result));
        if read {
            self.camp.rumours[n].believed = Some(believes);
            events.push(Event::Message(
                if believes {
                    "You watch the face while it is said. Whoever told you this believes it. That is not the same as its being so."
                } else {
                    "You watch the face while it is said. Whoever told you this does not believe it, and is selling it anyway."
                }
                .into(),
            ));
        }
    }

    /// The camp says where one of its own went down. It costs nothing
    /// and it is so, as far as anyone knows.
    pub(crate) fn ask_after(&mut self, n: usize, events: &mut Vec<Event>) {
        let Some(f) = self.legacy.fallen.get(n) else {
            return;
        };
        let (name, at) = (f.name.clone(), f.pos);
        let place = self.place_said(at).unwrap_or_else(|| {
            if at.level == 0 {
                "the open field".to_string()
            } else {
                "the dark under the barrows".to_string()
            }
        });
        let Some(line) = self.rumour_line(FactKind::LooterBody, &[]) else {
            return;
        };
        let line = sentence(&line.replace("{dead}", &name).replace("{place}", &place));
        events.push(Event::Message(format!("The old diggers: \"{line}\"")));
        if !self.pinned(at) {
            self.marks.push(Mark {
                pos: at,
                chalk: false,
                text: format!("{name} fell here"),
            });
        }
        if !self
            .camp
            .rumours
            .iter()
            .any(|r| r.topic == Topic::Body && r.text == line)
        {
            self.camp.rumours.push(Rumour {
                text: line,
                mound: self.mound_of(at).unwrap_or(NOWHERE),
                tier: RumourTier::DiggersWord,
                day: self.day(),
                truth: true,
                topic: Topic::Body,
                believed: None,
            });
        }
    }

    /// The mounds a sold secret has set the other gangs on, soonest
    /// sold first.
    pub(crate) fn mounds_sold(&self) -> Vec<usize> {
        let today = self.day();
        self.heard
            .sold
            .iter()
            .filter(|(m, day)| {
                today.saturating_sub(*day) <= rules().heard_days
                    && *m < self.mounds.len()
                    && self.mounds[*m].1 != MoundState::Plundered
            })
            .map(|(m, _)| *m)
            .collect()
    }

    /// What a true tell is worth against a kind of trap.
    pub(crate) fn tell_bonus(&self, kind: TrapKind) -> i32 {
        if self.heard.tells.contains(&kind) {
            rules().tell_bonus
        } else {
            0
        }
    }

    /// Leaves silver with the fence, for the scripted runs.
    pub fn qa_bank(&mut self, tenths: u32) {
        self.camp.banked += tenths;
    }

    /// One line of what rumour has done, for the scripted runs.
    pub fn rumour_line_of_state(&self) -> String {
        let count = |t: Topic| self.camp.rumours.iter().filter(|r| r.topic == t).count();
        let topics: Vec<String> = [
            Topic::Mound,
            Topic::WayIn,
            Topic::Rich,
            Topic::Danger,
            Topic::Theme,
            Topic::Tell,
            Topic::Rival,
            Topic::Door,
            Topic::Cache,
            Topic::Piece,
            Topic::Answer,
            Topic::Story,
            Topic::Talk,
            Topic::Body,
            Topic::Lord,
        ]
        .into_iter()
        .filter(|t| count(*t) > 0)
        .map(|t| format!("{t:?} {}", count(t)))
        .collect();
        format!(
            "rumours {} ({}); true {}; told {}; pins {}; tells {}; warned {}; sold {}; retired {}",
            self.camp.rumours.len(),
            topics.join(", "),
            self.camp.rumours.iter().filter(|r| r.truth).count(),
            self.camp.told,
            self.marks.iter().filter(|k| !k.chalk).count(),
            self.heard.tells.len(),
            self.heard.warned.len(),
            self.heard.sold.len(),
            self.camp.retired.len(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::camp::{Deal, Trader};
    use crate::entity::{ItemKind, ItemLocation};
    use crate::loot::Find;

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }

    fn beside(w: &mut World, trader: Trader) {
        let at = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(trader))
            .map(|(_, s)| s.pos)
            .expect("everyone is on the map");
        let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| at.offset(dx, dy))
            .find(|p| w.is_passable(*p))
            .expect("somewhere to stand");
        w.player_mut().pos = free;
        w.refresh_sight();
    }

    /// A generated field with its maze, and a rich thief at the rumour
    /// table.
    fn field(seed: u64) -> World {
        let mut w = World::new_game(
            seed,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        beside(&mut w, Trader::Diggers);
        w.camp.banked = 100_000_000;
        w
    }

    fn practice() -> World {
        let mut w = World::new_practice(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        w.start_at_camp(30);
        beside(&mut w, Trader::Diggers);
        w
    }

    fn buy(w: &mut World, tier: RumourTier, times: usize) {
        for _ in 0..times {
            w.camp.told = 0;
            w.perform(Action::Deal(Deal::Rumour(tier)));
        }
    }

    #[test]
    fn the_rules_load_and_every_topic_has_its_words() {
        let d = rules();
        assert_eq!(d.held, (3, 4, 5));
        for kind in [
            FactKind::MoundState,
            FactKind::MoundEntrance,
            FactKind::MoundRich,
            FactKind::Restless,
            FactKind::Danger,
            FactKind::GangWhereabouts,
            FactKind::LooterBody,
            FactKind::Cache,
            FactKind::SecretDoor,
            FactKind::Piece,
            FactKind::Answer,
        ] {
            assert!(
                text().rumour_facts.iter().any(|(k, _)| *k == kind),
                "{kind:?}"
            );
        }
        assert!(text()
            .rumour_facts
            .iter()
            .any(|(k, t)| *k == FactKind::Trap && t.contains("{trap}")));
        assert!(text()
            .rumour_facts
            .iter()
            .any(|(k, t)| *k == FactKind::DistrictTheme && t.contains("{direction}")));
        assert!(RumourRules::parse("(held: (1, 1, 1))").is_err());
    }

    #[test]
    fn what_is_told_of_a_generated_field_is_so_exactly_when_it_is_marked_true() {
        let mut w = field(7);
        let ways: Vec<usize> = w.ways_down().into_iter().map(|(m, _)| m).collect();
        let kept: Vec<usize> = w.kept_mounds().into_iter().map(|(m, _)| m).collect();
        assert!(!ways.is_empty() && !kept.is_empty());
        if w.rivals.is_empty() {
            w.new_rival().expect("a gang");
        }
        buy(&mut w, RumourTier::DiggersWord, 260);
        buy(&mut w, RumourTier::TavernTalk, 60);
        let count = |t: Topic| w.camp.rumours.iter().filter(|r| r.topic == t).count();
        for topic in [
            Topic::Mound,
            Topic::WayIn,
            Topic::Rich,
            Topic::Danger,
            Topic::Theme,
            Topic::Tell,
            Topic::Rival,
            Topic::Door,
            Topic::Cache,
            Topic::Story,
            Topic::Talk,
        ] {
            assert!(count(topic) > 0, "{topic:?}: {}", w.rumour_line_of_state());
        }
        for r in &w.camp.rumours {
            assert!(!r.text.contains('{') && !r.text.contains('['), "{}", r.text);
            match r.topic {
                Topic::Mound => assert_eq!(
                    r.text
                        .to_lowercase()
                        .contains(rumoured(w.mounds[r.mound].1)),
                    r.truth,
                    "{}",
                    r.text
                ),
                Topic::WayIn => assert_eq!(ways.contains(&r.mound), r.truth, "{}", r.text),
                Topic::Rich => {
                    let rank = w.mound_info[r.mound].rank;
                    assert_eq!(rank >= Rank::Warrior, r.truth, "{rank:?}: {}", r.text);
                }
                Topic::Danger => assert_eq!(kept.contains(&r.mound), r.truth, "{}", r.text),
                Topic::Talk | Topic::Story => assert!(r.truth),
                _ => {}
            }
        }
        // A way down is told once of each mound, true or false.
        let mut told: Vec<usize> = w
            .camp
            .rumours
            .iter()
            .filter(|r| r.topic == Topic::WayIn)
            .map(|r| r.mound)
            .collect();
        let all = told.len();
        told.sort_unstable();
        told.dedup();
        assert_eq!(told.len(), all);
        // Every true word of a hidden door has its pin on a door that
        // passes for wall, and no false one has.
        let on_door = w
            .marks()
            .iter()
            .filter(|k| k.text.starts_with("A hidden door"))
            .filter(|k| {
                w.structures()
                    .any(|(_, s)| s.pos == k.pos && s.kind == StructureKind::SecretDoor && s.hidden)
            })
            .count();
        let true_doors = w
            .camp
            .rumours
            .iter()
            .filter(|r| r.topic == Topic::Door && r.truth)
            .count();
        assert_eq!(on_door, true_doors);
        // A true tell is a kind of trap the field has; a false one is
        // of a kind it has not, and is worth nothing.
        for kind in &w.heard.tells {
            assert!(w.traps.iter().any(|t| t.kind == *kind));
            assert_eq!(w.tell_bonus(*kind), 1);
        }
        let tells = w.camp.rumours.iter().filter(|r| r.topic == Topic::Tell);
        assert_eq!(
            tells.clone().filter(|r| r.truth).count(),
            w.heard.tells.len()
        );
        // The old story came into the journal, a piece at a time.
        assert_eq!(count(Topic::Story), w.lore.journal.len());
    }

    #[test]
    fn the_old_diggers_hold_three_rumours_a_visit() {
        let mut w = practice();
        w.camp.banked = 10_000;
        for _ in 0..3 {
            w.perform(Action::Deal(Deal::Rumour(RumourTier::TavernTalk)));
        }
        assert_eq!((w.camp.rumours.len(), w.camp.told), (3, 3));
        let funds = w.funds();
        let said = messages(&w.perform(Action::Deal(Deal::Rumour(RumourTier::TavernTalk))));
        assert!(said.contains("all they will"), "{said}");
        assert_eq!((w.camp.rumours.len(), w.funds()), (3, funds));
        // There is no maze under the practice field, no piece of note
        // and no vault: nothing they would call a secret.
        let offer = w
            .offers(Trader::Diggers)
            .into_iter()
            .find(|o| o.deal == Deal::Rumour(RumourTier::SoldSecret))
            .expect("the row");
        assert!(!offer.live && offer.price == Some(1000));
    }

    #[test]
    fn a_sold_secret_is_always_so_and_the_other_gangs_hear_it_too() {
        let mut w = field(11);
        // A piece of note in the crypt of a sealed mound.
        let (m, tomb) = (0..w.mounds.len())
            .filter(|m| w.mounds[*m].1 == MoundState::Sealed)
            .find_map(|m| {
                let zone = w.zone_at(w.mounds[m].0);
                w.rooms
                    .iter()
                    .find(|r| r.level as usize == CRYPTS && r.zone == zone && zone != 0)
                    .map(|r| {
                        let (x, y, rw, rh) = r.rect;
                        (m, GridPos::new(CRYPTS, x + rw / 2, y + rh / 2))
                    })
            })
            .expect("a sealed mound with a chamber");
        let piece = w
            .put(Find::plain(ItemKind::Sword), ItemLocation::Ground(tomb))
            .expect("laid");
        w.items[piece.0 as usize].notable = true;
        w.origins.clear();
        w.note_origin(piece, tomb);
        assert!(w.has_secret());
        let vaults = w.open_answers().count();
        assert!(vaults > 0);
        buy(&mut w, RumourTier::SoldSecret, 12);
        assert!(w
            .camp
            .rumours
            .iter()
            .all(|r| r.truth && matches!(r.topic, Topic::WayIn | Topic::Piece | Topic::Answer)));
        let count = |w: &World, t: Topic| w.camp.rumours.iter().filter(|r| r.topic == t).count();
        // One piece, told once; an answer for each vault it was told of.
        assert_eq!(count(&w, Topic::Piece), 1);
        assert!(count(&w, Topic::Answer) > 0);
        assert_eq!(w.open_answers().count(), vaults - count(&w, Topic::Answer));
        assert!(w
            .marks()
            .iter()
            .any(|k| k.pos == tomb && k.text.contains("piece of note")));
        assert_eq!(w.heard.sold, vec![(m, w.day())]);
        assert_eq!(w.mounds_sold(), vec![m]);
        // Whoever sold it sold it twice: by the next restock a gang has
        // been through that mound.
        if w.rivals.is_empty() {
            w.new_rival().expect("a gang");
        }
        w.restock(&mut Vec::new());
        assert_eq!(w.mounds[m].1, MoundState::Plundered);
        assert!(w.mounds_sold().is_empty());
    }

    #[test]
    fn one_who_reads_faces_learns_whether_the_teller_believes_it() {
        let mut w = practice();
        w.camp.banked = 1_000_000;
        w.player_mut()
            .character
            .set_skill(crate::rules::Skill::Empathy, 6, 100_000);
        buy(&mut w, RumourTier::DiggersWord, 200);
        let read: Vec<&Rumour> = w
            .camp
            .rumours
            .iter()
            .filter(|r| r.believed.is_some())
            .collect();
        assert!(read.len() > 150, "{} read", read.len());
        let share = |truth: bool| {
            let of: Vec<&&Rumour> = read.iter().filter(|r| r.truth == truth).collect();
            of.iter().filter(|r| r.believed == Some(true)).count() * 100 / of.len().max(1)
        };
        // Most of what is so is believed; a good deal of what is not is
        // believed too.
        assert!(share(true) > 80, "{}", share(true));
        assert!((35..=85).contains(&share(false)), "{}", share(false));
        // One with no feeling for people learns nothing by looking.
        let mut w = practice();
        w.camp.banked = 1_000_000;
        w.player_mut()
            .character
            .set_skill(crate::rules::Skill::Empathy, 0, 100_000);
        buy(&mut w, RumourTier::DiggersWord, 60);
        let read = w
            .camp
            .rumours
            .iter()
            .filter(|r| r.believed.is_some())
            .count();
        assert!(read < 40, "{read} read");
    }

    #[test]
    fn a_true_warning_takes_the_edge_off_the_first_sight() {
        let mut w = field(7);
        let kept = w.kept_mounds();
        buy(&mut w, RumourTier::OldHand, 0);
        // Told true by one who was there, the kind is named and noted.
        let mut events = Vec::new();
        let told = (0..200)
            .find_map(|_| w.tell(Topic::Danger, RumourTier::DiggersWord, true, &mut events));
        let told = told.expect("a mound with something in it");
        let kind = kept
            .iter()
            .find(|(m, _)| *m == told.mound)
            .map(|(_, k)| *k)
            .expect("it is kept");
        assert!(told.text.contains(kind.name()), "{}", told.text);
        assert_eq!(w.heard.warned, vec![kind]);
        // And it goes in the creature journal.
        assert!(w.page(kind).is_some_and(|p| p.tell));
        // Told false, nothing is noted.
        let mut other = field(7);
        let lie = other
            .tell(Topic::Danger, RumourTier::DiggersWord, false, &mut events)
            .expect("a quiet mound");
        assert!(!kept.iter().any(|(m, _)| *m == lie.mound));
        assert!(other.heard.warned.is_empty());
    }
}
