//! Barrow lords: the masters of the great tombs.
//!
//! A lord sits in the lair of a great barrow or of a kings' district
//! with a guard of bone-walkers in mail. It has a name, cut over every
//! lintel near its hall, and a bane: bronze, its own sword buried apart
//! from it, its true name, or water it will not cross. Met with its
//! bane it is three easier to hit and takes double. The bane is written
//! down twice in the field: on a testament stone near the hall, which
//! is always true, and in the talk of the camp, which is not.
//!
//! When the fight starts a slab drops in the doorway behind the looter,
//! unless iron spikes were left on the threshold to jam it.

use std::collections::{HashSet, VecDeque};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::camp::{compass, sentence, Rumour, RumourTier};
use crate::check::{self, Difficulty};
use crate::data::data;
use crate::entity::{
    Condition, ItemId, ItemKind, ItemLocation, Material, OpenState, Quality, StructureId,
    StructureKind,
};
use crate::geom::GridPos;
use crate::light;
use crate::loot::{self, Find};
use crate::noise::Sound;
use crate::rules::Skill;
use crate::text::text;
use crate::tile::Tile;
use crate::world::{Event, World};

/// How near its hall a lord's name is read on the lintels.
pub const LINTEL_RADIUS: u32 = 12;
/// What its bane takes off a lord's Defence.
pub const BANE_DEFENCE: i32 = 3;
/// Dread that goes when a lord is destroyed.
pub const DREAD_LIFTED: i32 = 5;
/// Extra Hits of a bone-walker in mail.
pub const MAIL_HITS: u32 = 2;
/// How far a looter's voice carries a true name.
pub const NAME_REACH: u32 = 6;
/// Chance in a hundred that talk bought at camp is of a lord.
const TALK_OF_LORDS: u32 = 33;

/// The one thing a lord cannot bear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Bane {
    /// Its own sword, buried apart from it.
    OwnSword,
    Bronze,
    /// Its true name, said to its face by one who can read it.
    TrueName,
    /// Water: it will not cross it, and is weak to one who stands in it.
    Water,
}

impl Bane {
    /// As the camp and the stones put it.
    pub fn saying(self) -> &'static str {
        match self {
            Self::OwnSword => {
                "nothing cuts it deep but its own sword, and that was buried apart from it"
            }
            Self::Bronze => "bronze bites it where iron and steel will not",
            Self::TrueName => "it cannot bear its true name said to its face",
            Self::Water => "it will not cross water, and is weak before one who stands in it",
        }
    }

    /// As a modifier on a blow is labelled.
    fn label(self) -> &'static str {
        match self {
            Self::OwnSword => "its own sword",
            Self::Bronze => "bronze is its bane",
            Self::TrueName => "named to its face",
            Self::Water => "you stand in water",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Lord {
    pub actor: ActorId,
    pub name: String,
    /// Where it sits.
    pub home: GridPos,
    pub bane: Bane,
    /// Its own sword, where that is its bane.
    pub sword: Option<ItemId>,
    /// The stone near its hall that tells the truth of it.
    pub testament: Option<StructureId>,
    /// The looter has read its name.
    pub name_known: bool,
    /// The looter knows its bane for a fact.
    pub known: bool,
    /// What the camp has said its bane is, true or not.
    pub said: Option<Bane>,
    /// Its true name has been said to its face.
    pub named: bool,
    /// The slab has dropped, or been jammed.
    pub sealed: bool,
    pub slain: bool,
}

impl World {
    pub fn lords(&self) -> &[Lord] {
        &self.lords
    }

    pub(crate) fn lord_of(&self, actor: ActorId) -> Option<usize> {
        self.lords.iter().position(|l| l.actor == actor)
    }

    /// The hall a lord sits in: left, top, width, height, walls and all.
    fn hall_of(&self, home: GridPos) -> (i32, i32, i32, i32) {
        self.rooms
            .iter()
            .filter(|r| r.level as usize == home.level && r.holds(home))
            .map(|r| r.rect)
            .min_by_key(|(_, _, w, h)| w * h)
            .unwrap_or((home.x - 3, home.y - 3, 7, 7))
    }

    fn in_hall(&self, home: GridPos, pos: GridPos) -> bool {
        let (x, y, w, h) = self.hall_of(home);
        pos.level == home.level && pos.x > x && pos.y > y && pos.x < x + w - 1 && pos.y < y + h - 1
    }

    // ---- generation ----------------------------------------------------

    /// Sets a lord on its seat with its guard about it. Its name and
    /// bane are settled once the whole field is made.
    pub(crate) fn seat_lord(&mut self, seat: GridPos, posts: &mut Vec<GridPos>) {
        if self.spawn_actor(ActorKind::BarrowLord, seat).is_none() {
            return;
        }
        let guard = self.rng.range(2, 4);
        for _ in 0..guard {
            let post = posts
                .pop()
                .filter(|p| self.creature_can_enter(*p))
                .or_else(|| {
                    (-2..=2)
                        .flat_map(|dy| (-2..=2).map(move |dx| seat.offset(dx, dy)))
                        .find(|p| self.creature_can_enter(*p))
                });
            if let Some(id) = post.and_then(|p| self.spawn_actor(ActorKind::BoneWalker, p)) {
                self.actors[id.0 as usize].extra_hits = MAIL_HITS;
            }
        }
    }

    /// Gives every lord of the field its name, its bane and the stone
    /// that tells of both.
    pub(crate) fn found_lords(&mut self) {
        let seated: Vec<(ActorId, GridPos)> = self
            .actors()
            .filter(|(id, a)| a.kind == ActorKind::BarrowLord && self.lord_of(*id).is_none())
            .map(|(id, a)| (id, a.pos))
            .collect();
        for (actor, home) in seated {
            let t = text();
            let name = format!(
                "{} {}",
                self.rng.choose(&t.dead_given.iter().collect::<Vec<_>>()),
                self.rng.choose(&t.dead_epithets.iter().collect::<Vec<_>>())
            );
            let about = self.about_hall(home);
            let mut banes = vec![Bane::Bronze, Bane::TrueName];
            if !about.tombs.is_empty() {
                banes.push(Bane::OwnSword);
            }
            if about.water {
                banes.push(Bane::Water);
            }
            let bane = self.rng.choose(&banes);
            let sword = (bane == Bane::OwnSword)
                .then(|| {
                    let tomb = self.rng.choose(&about.tombs);
                    let storage = self.structure(tomb).container?;
                    let find = Find {
                        quality: Some(Quality {
                            material: Material::Steel,
                            condition: Condition::Pristine,
                        }),
                        notable: true,
                        ..Find::plain(ItemKind::Sword)
                    };
                    self.put(find, ItemLocation::Container(storage))
                })
                .flatten();
            // A sword that found no room leaves bronze.
            let bane = if bane == Bane::OwnSword && sword.is_none() {
                Bane::Bronze
            } else {
                bane
            };
            let testament = (!about.walls.is_empty()).then(|| {
                let at = self.rng.choose(&about.walls);
                self.spawn_structure(StructureKind::Tablet, at)
            });
            self.lords.push(Lord {
                actor,
                name,
                home,
                bane,
                sword,
                testament,
                name_known: false,
                known: false,
                said: None,
                named: false,
                sealed: false,
                slain: false,
            });
        }
    }

    /// What lies about a hall, outside it: tombs to lay a sword in, bare
    /// floor by a wall for a stone, and whether there is water.
    fn about_hall(&self, home: GridPos) -> About {
        let l = home.level;
        let mut about = About::default();
        let mut seen = HashSet::from([(home.x, home.y)]);
        let mut queue = VecDeque::from([(home.x, home.y, 0u32)]);
        while let Some((x, y, steps)) = queue.pop_front() {
            let here = GridPos::new(l, x, y);
            let cell = self.levels[l].cell(x, y);
            let outside = !self.in_hall(home, here) && steps >= 6;
            if let Some(cell) = cell.filter(|_| outside) {
                if matches!(cell.tile, Tile::Water { .. }) && steps <= 25 {
                    about.water = true;
                }
                for s in &cell.structures {
                    let st = self.structure(*s);
                    if matches!(
                        st.kind,
                        StructureKind::Sarcophagus | StructureKind::Chest | StructureKind::Coffin
                    ) && st.container.is_some()
                    {
                        about.tombs.push(*s);
                    }
                }
                let by_wall = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .any(|(dx, dy)| matches!(self.levels[l].tile(x + dx, y + dy), Tile::Wall(_)));
                let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .filter(|(dx, dy)| self.levels[l].tile(x + dx, y + dy).is_walkable())
                    .count();
                if by_wall
                    && open == 3
                    && steps <= 30
                    && !cell.has_entities()
                    && matches!(cell.tile, Tile::StoneFloor { .. } | Tile::EarthFloor)
                {
                    about.walls.push(here);
                }
            }
            if steps >= 60 {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if self.levels[l].tile(nx, ny).is_walkable() && seen.insert((nx, ny)) {
                    queue.push_back((nx, ny, steps + 1));
                }
            }
        }
        about
    }

    // ---- what the looter learns ----------------------------------------

    /// After every action: the name on the lintels, read in passing.
    pub(crate) fn lord_settle(&mut self, events: &mut Vec<Event>) {
        if self.lords.is_empty() {
            return;
        }
        let here = self.player().pos;
        for i in 0..self.lords.len() {
            let lord = &self.lords[i];
            if lord.name_known
                || lord.slain
                || lord.home.level != here.level
                || lord.home.distance(here) > LINTEL_RADIUS
            {
                continue;
            }
            self.lords[i].name_known = true;
            events.push(Event::Message(format!(
                "One name is cut over every lintel here, deep and often: {}. Whoever it was is not far, and was not forgotten.",
                self.lords[i].name
            )));
        }
    }

    /// Reads a stone, if it is a lord's testament. False for any other.
    pub(crate) fn read_testament(&mut self, stone: StructureId, events: &mut Vec<Event>) -> bool {
        let Some(i) = self.lords.iter().position(|l| l.testament == Some(stone)) else {
            return false;
        };
        let lord = &self.lords[i];
        let mut line = format!(
            "A mourner's stone for {}. Between the praises someone who knew it in life has cut the thing that matters: {}.",
            lord.name,
            lord.bane.saying()
        );
        match lord.bane {
            Bane::OwnSword => {
                if let Some(at) = lord.sword.and_then(|s| self.item_pos(s)) {
                    let (dx, dy) = (at.x - lord.home.x, at.y - lord.home.y);
                    line += &format!(
                        " The sword was laid {} paces {} of its hall.",
                        dx.abs().max(dy.abs()),
                        compass(dx, dy)
                    );
                }
            }
            Bane::TrueName => {
                line += " The true name is cut below in the old letters. You could say it, if your Lore is up to the reading.";
            }
            _ => {}
        }
        line += " Last, smaller: the door of its hall falls behind whoever goes in, and iron left on the threshold will hold it.";
        events.push(Event::Message(line));
        let lord = &mut self.lords[i];
        lord.name_known = true;
        lord.known = true;
        true
    }

    /// What the looter knows of a lord, for one who looks at it.
    pub(crate) fn lord_known(&self, actor: ActorId) -> Option<String> {
        let lord = &self.lords[self.lord_of(actor)?];
        if !lord.name_known {
            return None;
        }
        let mut line = format!("This is {}.", lord.name);
        if lord.known {
            line += &format!(" You know this of it: {}.", lord.bane.saying());
        } else if let Some(said) = lord.said {
            line += &format!(" They say at camp that {}.", said.saying());
        }
        Some(line)
    }

    /// Talk of a lord at camp, in place of talk of a mound. Tavern talk
    /// gives the name; a digger's word gives a bane, which may be wrong.
    pub(crate) fn lord_rumour(&mut self, tier: RumourTier, events: &mut Vec<Event>) -> bool {
        let fresh: Vec<usize> = (0..self.lords.len())
            .filter(|i| {
                let l = &self.lords[*i];
                !l.slain
                    && !l.known
                    && match tier {
                        RumourTier::TavernTalk => !l.name_known,
                        _ => l.said.is_none(),
                    }
            })
            .collect();
        if fresh.is_empty() || !self.play_rng.percent(TALK_OF_LORDS) {
            return false;
        }
        let i = fresh[self.play_rng.below_incl(fresh.len() as u32 - 1) as usize];
        let (home, name, bane) = {
            let l = &self.lords[i];
            (l.home, l.name.clone(), l.bane)
        };
        // The mound it lies under, or nearest to.
        let Some(mound) = (0..self.mounds.len()).min_by_key(|m| {
            let p = self.mounds[*m].0;
            (p.x - home.x).pow(2) + (p.y - home.y).pow(2)
        }) else {
            return false;
        };
        let pos = self.mounds[mound].0;
        let from = self.camp.trailhead.unwrap_or(GridPos::new(0, 0, 0));
        let (dx, dy) = (pos.x - from.x, pos.y - from.y);
        let place = format!(
            "the mound {} paces {} of the signpost",
            dx.abs().max(dy.abs()),
            compass(dx, dy)
        );
        let t = text();
        let row = &data().camp.rumours[tier as usize];
        let truth = self.play_rng.range(1, 20) as u32 <= row.truth;
        let (lines, told) = match tier {
            RumourTier::TavernTalk => (&t.lord_names, None),
            _ => {
                let told = if truth {
                    bane
                } else {
                    let others: Vec<Bane> =
                        [Bane::OwnSword, Bane::Bronze, Bane::TrueName, Bane::Water]
                            .into_iter()
                            .filter(|b| *b != bane)
                            .collect();
                    self.play_rng.choose(&others)
                };
                (&t.lord_weaknesses, Some(told))
            }
        };
        let line = &lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize];
        let said = sentence(
            &line
                .replace("{mound}", &place)
                .replace("{boss}", &name)
                .replace("{weakness}", told.map_or("", |b| b.saying())),
        );
        events.push(Event::Message(format!("The old diggers: \"{said}\"")));
        let day = (self.turn() / (light::DAY_TURNS + light::NIGHT_TURNS)) as u32 + 1;
        self.camp.rumours.push(Rumour {
            text: said,
            mound,
            tier,
            day,
            // A name is a name; only a bane can be wrong.
            truth: told.is_none() || truth,
            topic: crate::rumour::Topic::Lord,
            believed: None,
        });
        let lord = &mut self.lords[i];
        lord.name_known = true;
        if told.is_some() {
            lord.said = told;
        }
        true
    }

    // ---- the fight -----------------------------------------------------

    /// The label of a lord's bane, if the looter has it to hand now.
    pub(crate) fn bane_in_hand(&self, target: ActorId) -> Option<&'static str> {
        let lord = &self.lords[self.lord_of(target)?];
        let (item, _) = self.wielded();
        let met = match lord.bane {
            Bane::OwnSword => item.is_some() && item == lord.sword,
            Bane::Bronze => item.is_some_and(|i| {
                self.item(i)
                    .quality
                    .is_some_and(|q| q.material == Material::Bronze)
            }),
            Bane::TrueName => lord.named,
            Bane::Water => {
                let p = self.player().pos;
                matches!(self.levels[p.level].tile(p.x, p.y), Tile::Water { .. })
            }
        };
        met.then_some(lord.bane.label())
    }

    /// A blow with the bane has landed: now the looter knows.
    pub(crate) fn bane_shown(&mut self, target: ActorId, events: &mut Vec<Event>) {
        let Some(i) = self.lord_of(target) else {
            return;
        };
        if !self.lords[i].known {
            self.lords[i].known = true;
            events.push(Event::Message(format!(
                "It gives back from the blow as from nothing else. So it is true: {}.",
                self.lords[i].bane.saying()
            )));
        }
    }

    /// Whether the looter can say a lord's true name to it from here.
    pub fn can_speak_name(&self, actor: ActorId) -> bool {
        let Some(i) = self.lord_of(actor) else {
            return false;
        };
        let lord = &self.lords[i];
        let a = self.actor(actor);
        lord.bane == Bane::TrueName
            && lord.known
            && !lord.named
            && a.alive
            && a.pos.level == self.player().pos.level
            && a.pos.distance(self.player().pos) <= NAME_REACH
    }

    /// Says the true name: Lore at Standard. It may be tried again.
    pub(crate) fn speak_name(&mut self, actor: ActorId, events: &mut Vec<Event>) -> u32 {
        if self.actor(actor).kind == ActorKind::LichDragon {
            return self.speak_wyrm_name(actor, events);
        }
        if !self.can_speak_name(actor) {
            events.push(Event::Message(
                "You have no name to say that it would know.".into(),
            ));
            return cost::FREE;
        }
        let i = self.lord_of(actor).expect("checked above");
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Lore,
            Difficulty::Standard,
            Vec::new(),
        );
        let said = result.success;
        events.push(Event::Check(result));
        let here = self.player().pos;
        self.make_noise(here, 5, Sound::Step, ActorId::PLAYER, true, events);
        if said {
            self.lords[i].named = true;
            events.push(Event::Message(format!(
                "You say the name as the stone gave it, in the old tongue. {} stops as if struck. While this fight lasts it is 3 easier to hit and takes double.",
                self.lords[i].name
            )));
        } else {
            events.push(Event::Message(
                "The old sounds will not sit right in your mouth, and what you say is no name at all. It can be tried again.".into(),
            ));
        }
        cost::WAIT
    }

    /// A lord's turn, where it is not the common one: the slab, and the
    /// water it will not go into.
    pub(crate) fn lord_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if self.actor(id).kind != ActorKind::BarrowLord {
            return None;
        }
        let i = self.lord_of(id)?;
        let player = self.player().pos;
        // Nobody walks into its hall unmarked, however softly.
        if self.actor(id).mind.state != State::Hunting {
            if self.lords[i].sealed || !self.in_hall(self.lords[i].home, player) {
                return None;
            }
            self.start_hunting(id, false, events);
        }
        if !self.lords[i].sealed && self.in_hall(self.lords[i].home, player) {
            self.lords[i].sealed = true;
            self.drop_slab(i, events);
        }
        let wet = matches!(
            self.levels[player.level].tile(player.x, player.y),
            Tile::Water { .. }
        );
        if self.lords[i].bane == Bane::Water && wet && player.level == self.actor(id).pos.level {
            if self.is_visible(self.actor(id).pos) && !self.actor(id).smelled {
                self.actors[id.0 as usize].smelled = true;
                events.push(Event::Message(
                    "It comes to the edge of the water and no further. It will not put a foot in."
                        .into(),
                ));
            }
            // It will come as near as dry stone lets it, and strike from there.
            if self.actor(id).pos.is_adjacent(player) {
                return None;
            }
            return Some(cost::WAIT);
        }
        None
    }

    /// The doorways of a hall: the open tiles of its wall.
    pub(crate) fn doorways(&self, home: GridPos) -> Vec<GridPos> {
        let (x, y, w, h) = self.hall_of(home);
        let mut out = Vec::new();
        for py in y..y + h {
            for px in x..x + w {
                let edge = px == x || py == y || px == x + w - 1 || py == y + h - 1;
                if edge && self.levels[home.level].tile(px, py).is_walkable() {
                    out.push(GridPos::new(home.level, px, py));
                }
            }
        }
        out
    }

    fn drop_slab(&mut self, i: usize, events: &mut Vec<Event>) {
        let home = self.lords[i].home;
        let player = self.player().pos;
        let mut doors = self.doorways(home);
        doors.sort_by_key(|d| (d.x - player.x).pow(2) + (d.y - player.y).pow(2));
        let Some(door) = doors.into_iter().find(|d| {
            self.actor_at(*d).is_none()
                && self.levels[d.level]
                    .cell(d.x, d.y)
                    .is_some_and(|c| c.structures.is_empty())
        }) else {
            return;
        };
        // Iron on the threshold jams it.
        let spikes = self.levels[door.level].cell(door.x, door.y).and_then(|c| {
            c.items
                .iter()
                .copied()
                .find(|it| self.item(*it).kind == ItemKind::Spikes)
        });
        self.make_noise(door, 8, Sound::StoneLid, ActorId::PLAYER, true, events);
        if let Some(spikes) = spikes {
            let left = self.item(spikes).count.saturating_sub(1);
            if left == 0 {
                self.destroy_item(spikes);
            } else {
                self.items[spikes.0 as usize].count = left;
            }
            events.push(Event::Message(
                "Stone grinds in the lintel behind you. The slab drops a hand's breadth, bites on the iron you left on the threshold, and hangs there. The way out is open.".into(),
            ));
            return;
        }
        self.spawn_structure(StructureKind::Slab, door);
        events.push(Event::Message(
            "Stone grinds in the lintel behind you, and a slab as thick as a man drops into the doorway. You are shut in with it.".into(),
        ));
    }

    /// A lord is destroyed: its piece of note lies where it fell, and
    /// the dread of the place lifts.
    pub(crate) fn lord_falls(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let Some(i) = self.lord_of(id) else {
            return;
        };
        if self.lords[i].slain {
            return;
        }
        self.lords[i].slain = true;
        let at = self.actor(id).pos;
        let tier = self.district_at(at).map_or(2, |d| d.tier).clamp(1, 5);
        let burial = loot::Burial::new(loot::Rank::Royal, tier, loot::TombState::SealedDry);
        let piece = loot::notable(&mut self.play_rng, burial);
        if let Some(item) = self.put(piece, ItemLocation::Ground(at)) {
            self.note_origin(item, at);
            // It is the thing the sorceress asks for in her fifth errand.
            self.items[item.0 as usize].errand =
                crate::story::errand_wanting(crate::story::Want::LordsPiece);
        }
        let name = self.lords[i].name.clone();
        events.push(Event::Message(format!(
            "{name} sits down on the floor of its own hall, and what it wore rolls away across the stone. The name on the lintels is only a name now."
        )));
        let p = self.player_mut();
        let lifted = DREAD_LIFTED.min(p.dread.max(0));
        p.dread -= lifted;
        if lifted > 0 {
            events.push(Event::Message(format!(
                "Something goes out of the air of the place. Your dread is {lifted} the less."
            )));
        }
    }

    // ---- for the test scripts ------------------------------------------

    /// How the nearest lord stands: its name, bane and what is known.
    pub fn lord_line(&self) -> String {
        let here = self.player().pos;
        let Some(l) = self
            .lords
            .iter()
            .min_by_key(|l| (l.home.level != here.level, l.home.distance(here)))
        else {
            return "no lord".to_string();
        };
        let slabs = self
            .structures()
            .filter(|(_, s)| s.kind == StructureKind::Slab && s.state == OpenState::Closed)
            .count();
        format!(
            "lords {} | {} at {},{},{} bane {:?} name {} known {} said {:?} named {} sealed {} slain {} slabs {}",
            self.lords.len(),
            l.name,
            l.home.level,
            l.home.x,
            l.home.y,
            l.bane,
            l.name_known,
            l.known,
            l.said,
            l.named,
            l.sealed,
            l.slain,
            slabs
        )
    }

    /// The testament stone of the nearest lord, and a free tile beside it.
    pub fn lord_stone(&self) -> Option<(StructureId, GridPos)> {
        let here = self.player().pos;
        let lord = self
            .lords
            .iter()
            .filter(|l| l.testament.is_some())
            .min_by_key(|l| (l.home.level != here.level, l.home.distance(here)))?;
        let stone = lord.testament?;
        let at = self.structure(stone).pos;
        let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| at.offset(dx, dy))
            .find(|p| self.creature_can_enter(*p))?;
        Some((stone, beside))
    }

    /// A free tile inside the hall of the nearest lord, by a doorway.
    pub fn lord_threshold(&self) -> Option<GridPos> {
        let here = self.player().pos;
        let lord = self
            .lords
            .iter()
            .min_by_key(|l| (l.home.level != here.level, l.home.distance(here)))?;
        let home = lord.home;
        self.doorways(home)
            .into_iter()
            .flat_map(|d| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .map(move |(dx, dy)| d.offset(dx, dy))
            })
            .find(|p| self.in_hall(home, *p) && self.creature_can_enter(*p))
    }
}

#[derive(Default)]
struct About {
    tombs: Vec<StructureId>,
    walls: Vec<GridPos>,
    water: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::EquipSlot;
    use crate::fight::Blow;
    use crate::restock::Room;
    use crate::world::{Interaction, InteractionTarget};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A hall on the right with one doorway, a passage, and a room on
    /// the left with a sarcophagus in it.
    const TOMB: &[&str] = &[
        "#########################",
        "#.......#.......#.......#",
        "#@......................#",
        "#.......#.......#.......#",
        "#########################",
    ];

    fn tomb(bane: Bane) -> (World, ActorId) {
        let mut w = World::from_rows(TOMB, Background::Knight, 3);
        w.no_wandering = true;
        w.rooms.push(Room {
            level: 1,
            rect: (16, 0, 9, 5),
            zone: 0,
            lair: true,
            entered: false,
            news: None,
        });
        w.spawn_structure(StructureKind::Sarcophagus, at(3, 1));
        let mut posts = vec![at(22, 1), at(22, 3)];
        w.seat_lord(at(21, 2), &mut posts);
        // Roll until the bane wanted comes up.
        for seed in 0..200 {
            let mut t = w.clone();
            t.rng = crate::rng::Rng::new(seed);
            t.found_lords();
            if t.lords[0].bane == bane {
                let lord = t.lords[0].actor;
                for a in t.actors.iter_mut().skip(1) {
                    a.met = true;
                }
                return (t, lord);
            }
        }
        panic!("no roll gave {bane:?}");
    }

    fn put(w: &mut World, pos: GridPos) {
        w.player_mut().pos = pos;
        w.refresh_sight();
    }

    fn arm(w: &mut World, kind: ItemKind, material: Material) -> ItemId {
        let slot = EquipSlot::MainHand;
        if let Some(old) = w.player().equipment[slot.index()] {
            w.destroy_item(old);
        }
        let id = w
            .spawn_item(kind, ItemLocation::Equipped(slot))
            .expect("a hand for it");
        w.items[id.0 as usize].quality = Some(Quality {
            material,
            condition: Condition::Pristine,
        });
        id
    }

    #[test]
    fn a_lord_has_a_name_a_guard_and_a_stone_that_tells_the_truth() {
        let (mut w, lord) = tomb(Bane::Bronze);
        let l = w.lords[0].clone();
        assert!(l.name.contains(' '), "{}", l.name);
        let guard = w
            .actors()
            .filter(|(_, a)| a.kind == ActorKind::BoneWalker && a.extra_hits == MAIL_HITS)
            .count();
        assert!((2..=4).contains(&guard), "{guard} guards");
        // The name is on the lintels before the hall is reached.
        put(&mut w, at(9, 2));
        let events = w.perform(Action::Wait);
        assert!(messages(&events).contains(&l.name), "{}", messages(&events));
        assert!(w.lords[0].name_known && !w.lords[0].known);
        // The stone stands outside the hall and says what the bane is.
        let stone = l.testament.expect("a testament");
        let pos = w.structure(stone).pos;
        assert!(!w.in_hall(l.home, pos));
        let mut events = Vec::new();
        assert!(w.read_testament(stone, &mut events));
        assert!(messages(&events).contains("bronze bites it"));
        assert!(w.lords[0].known);
        assert!(w.lord_known(lord).unwrap().contains("bronze"));
    }

    #[test]
    fn bronze_is_three_easier_and_does_double_to_a_lord_whose_bane_it_is() {
        let (mut w, lord) = tomb(Bane::Bronze);
        put(&mut w, at(20, 2));
        w.lords[0].sealed = true;
        arm(&mut w, ItemKind::Sword, Material::Steel);
        let steel = w.attack_chance(lord, Blow::Strike);
        assert_eq!(w.bane_in_hand(lord), None);
        arm(&mut w, ItemKind::Sword, Material::Bronze);
        assert_eq!(w.bane_in_hand(lord), Some("bronze is its bane"));
        let bronze = w.attack_chance(lord, Blow::Strike);
        assert!(bronze > steel, "{bronze} against {steel}");
        let mut said = String::new();
        for seed in 0..300 {
            let mut t = w.clone();
            t.play_rng = crate::rng::Rng::new(seed);
            let events = t.perform(Action::Interact(
                InteractionTarget::Actor(lord),
                Interaction::Attack(Blow::Strike),
            ));
            said = messages(&events);
            if said.contains("doubled") {
                assert!(t.lords[0].known, "a blow with the bane shows it");
                break;
            }
        }
        assert!(said.contains("doubled: bronze is its bane"), "{said}");
        assert!(said.contains("So it is true"), "{said}");
    }

    #[test]
    fn its_own_sword_lies_in_a_tomb_outside_the_hall() {
        let (mut w, lord) = tomb(Bane::OwnSword);
        let sword = w.lords[0].sword.expect("a sword was laid");
        let lies = w.item_pos(sword).expect("it lies somewhere");
        assert_eq!(lies, at(3, 1), "in the sarcophagus");
        let stone = w.lords[0].testament.unwrap();
        let mut events = Vec::new();
        w.read_testament(stone, &mut events);
        assert!(
            messages(&events).contains("paces west of its hall"),
            "{}",
            messages(&events)
        );
        // In the hand it is the bane; another sword is not.
        put(&mut w, at(20, 2));
        arm(&mut w, ItemKind::Sword, Material::Steel);
        assert_eq!(w.bane_in_hand(lord), None);
        let slot = EquipSlot::MainHand;
        let old = w.player().equipment[slot.index()].unwrap();
        w.destroy_item(old);
        w.detach(sword);
        w.items[sword.0 as usize].location = ItemLocation::Equipped(slot);
        w.player_mut().equipment[slot.index()] = Some(sword);
        assert_eq!(w.bane_in_hand(lord), Some("its own sword"));
    }

    #[test]
    fn the_true_name_is_said_with_lore_once_the_stone_is_read() {
        let (mut w, lord) = tomb(Bane::TrueName);
        put(&mut w, at(18, 2));
        w.lords[0].sealed = true;
        assert!(!w.can_speak_name(lord), "not before the stone is read");
        let stone = w.lords[0].testament.unwrap();
        let mut events = Vec::new();
        w.read_testament(stone, &mut events);
        assert!(w.can_speak_name(lord));
        let target = InteractionTarget::Actor(lord);
        let mut named = false;
        for seed in 0..200 {
            let mut t = w.clone();
            t.play_rng = crate::rng::Rng::new(seed);
            let events = t.perform(Action::Interact(target, Interaction::SpeakName));
            if t.lords[0].named {
                assert!(messages(&events).contains("stops as if struck"));
                assert_eq!(t.bane_in_hand(lord), Some("named to its face"));
                assert!(!t.can_speak_name(lord));
                named = true;
                break;
            }
            assert!(messages(&events).contains("no name at all"));
        }
        assert!(named);
    }

    #[test]
    fn the_slab_drops_behind_the_looter_unless_iron_holds_it() {
        let (mut w, lord) = tomb(Bane::Bronze);
        put(&mut w, at(17, 2));
        w.actors[lord.0 as usize].mind.state = State::Hunting;
        let mut events = Vec::new();
        w.lord_turn(lord, &mut events);
        assert!(
            messages(&events).contains("shut in with it"),
            "{}",
            messages(&events)
        );
        let slab = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Slab)
            .map(|(id, s)| (id, s.pos))
            .expect("a slab");
        assert_eq!(slab.1, at(16, 2), "in the doorway");
        assert!(!w.is_passable(at(16, 2)));
        // It can be heaved up again.
        assert_eq!(w.jobs_for(slab.0), vec![crate::task::Job::LiftSlab]);
        // Once only.
        let mut events = Vec::new();
        w.lord_turn(lord, &mut events);
        assert!(messages(&events).is_empty());

        // With spikes on the threshold it jams.
        let (mut w, lord) = tomb(Bane::Bronze);
        put(&mut w, at(17, 2));
        let spikes = w
            .spawn_item(ItemKind::Spikes, ItemLocation::Ground(at(16, 2)))
            .unwrap();
        let had = w.item(spikes).count;
        w.actors[lord.0 as usize].mind.state = State::Hunting;
        let mut events = Vec::new();
        w.lord_turn(lord, &mut events);
        assert!(
            messages(&events).contains("hangs there"),
            "{}",
            messages(&events)
        );
        assert!(w.is_passable(at(16, 2)));
        assert!(!w.structures().any(|(_, s)| s.kind == StructureKind::Slab));
        assert_eq!(w.item(spikes).count, had - 1);
    }

    #[test]
    fn a_fallen_lord_leaves_a_piece_of_note_and_lifts_the_dread() {
        let (mut w, lord) = tomb(Bane::Bronze);
        put(&mut w, at(20, 2));
        w.player_mut().dread = 7;
        let hits = ActorKind::BarrowLord.stats().unwrap().hits;
        let mut events = Vec::new();
        w.hurt_creature(lord, hits, &mut events);
        let said = messages(&events);
        assert!(said.contains(&w.lords[0].name), "{said}");
        assert!(said.contains("5 the less"), "{said}");
        assert_eq!(w.player().dread, 2);
        assert!(w.lords[0].slain);
        let cell = w.levels[1].cell(21, 2).unwrap();
        let piece = *cell.items.iter().find(|i| w.item(**i).notable).unwrap();
        // It is the piece the sorceress's fifth errand asks for.
        assert_eq!(
            w.item(piece).errand,
            crate::story::errand_wanting(crate::story::Want::LordsPiece)
        );
        assert_eq!(w.item(piece).errand, Some(5));
    }

    #[test]
    fn in_a_generated_field_the_lord_wakes_and_shuts_the_looter_in() {
        let thief = Background::Thief;
        let mut w = World::new_game(7, "Ansa", thief.character(), Some(thief));
        w.no_wandering = true;
        let home = w.lords[0].home;
        w.player_mut().pos = home;
        let at = w.lord_threshold().expect("a way into the hall");
        put(&mut w, at);
        let lord = w.lords[0].actor;
        let mut said = String::new();
        for _ in 0..30 {
            said += &messages(&w.perform(Action::Wait));
            said += "\n";
            if w.lords[0].sealed || w.over.is_some() {
                break;
            }
        }
        assert!(
            w.lords[0].sealed,
            "{:?} parked {} at {:?}, looter {:?}\n{said}",
            w.actor(lord).mind.state,
            w.actor(lord).parked,
            w.actor(lord).pos,
            w.player().pos
        );
        assert!(w
            .structures()
            .any(|(_, s)| s.kind == StructureKind::Slab && s.state == OpenState::Closed));
    }

    #[test]
    fn the_camp_talks_of_lords_and_a_diggers_word_may_be_wrong() {
        let thief = Background::Thief;
        let mut w = World::new_game(7, "Ansa", thief.character(), Some(thief));
        assert!(!w.lords.is_empty(), "the near field has a lord");
        for l in &w.lords {
            assert!(l.testament.is_some(), "{} has a stone", l.name);
        }
        let mut names = 0;
        let mut banes = (0, 0);
        for seed in 0..400 {
            let mut t = w.clone();
            t.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            if t.lord_rumour(RumourTier::TavernTalk, &mut events) {
                names += 1;
                let l = t.lords.iter().find(|l| l.name_known).expect("one is named");
                assert!(messages(&events).contains(&l.name));
            }
            let mut events = Vec::new();
            if t.lord_rumour(RumourTier::DiggersWord, &mut events) {
                let l = t
                    .lords
                    .iter()
                    .find(|l| l.said.is_some())
                    .expect("one is told of");
                assert!(!l.known, "talk is not knowledge");
                if l.said == Some(l.bane) {
                    banes.0 += 1;
                } else {
                    banes.1 += 1;
                }
            }
        }
        assert!((80..=190).contains(&names), "{names} of 400");
        assert!(banes.0 > banes.1 && banes.1 > 0, "{banes:?}");
        // Nothing more is said of one whose bane is known.
        for l in w.lords.iter_mut() {
            l.known = true;
        }
        let mut events = Vec::new();
        for _ in 0..50 {
            assert!(!w.lord_rumour(RumourTier::DiggersWord, &mut events));
        }
    }
}
