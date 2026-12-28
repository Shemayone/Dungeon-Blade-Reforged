//! A word the first time something happens on an expedition (part 14e).
//! Each shows once per world, as
//! [`Event::Hint`]; the front end shows hints only when they are on.
//! Words in `data/text/hints.ron`.

#[cfg(test)]
use std::collections::VecDeque;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::entity::StructureKind;
use crate::geom::Dir8;
#[cfg(test)]
use crate::geom::GridPos;
use crate::world::{Event, World};

/// The first six bits in older saves record the diggers' boards.
/// Keep these offsets so a hint already seen stays seen.
pub const TIPS: usize = 6;

/// The first times worth a word, in the order of `firsts` ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum First {
    Dark,
    Sealed,
    Fight,
    Load,
    Trap,
    Wound,
    Night,
    Bridge,
    Engine,
    Glass,
    // Keep every existing bit in the saved mask in place.
    LastBreath,
    LoadedBridge,
}

impl First {
    pub const ALL: [First; 12] = [
        First::Dark,
        First::Sealed,
        First::Fight,
        First::Load,
        First::Trap,
        First::Wound,
        First::Night,
        First::Bridge,
        First::Engine,
        First::Glass,
        First::LastBreath,
        First::LoadedBridge,
    ];

    pub fn id(self) -> &'static str {
        match self {
            First::Dark => "dark",
            First::Sealed => "sealed",
            First::Fight => "fight",
            First::Load => "load",
            First::Trap => "trap",
            First::Wound => "wound",
            First::Night => "night",
            First::Bridge => "bridge",
            First::Engine => "engine",
            First::Glass => "glass",
            First::LastBreath => "last_breath",
            First::LoadedBridge => "loaded_bridge",
        }
    }

    /// Its bit in [`Hints::shown`], after the boards'.
    fn bit(self) -> u32 {
        1 << (TIPS + self as usize)
    }
}

/// What has been told in this world. It is carried from field to field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hints {
    /// A bit for each board, then one for each first time.
    pub shown: u32,
}

#[derive(Debug, Deserialize)]
struct Row {
    id: String,
    text: String,
}

/// Always available inside the pack, independent of first-time hints.
#[derive(Debug, Deserialize)]
pub struct PackText {
    pub choose: String,
    pub drag: String,
    pub drop_here: String,
    pub blocked: String,
    pub place: String,
    pub transfer: String,
    pub ready: String,
    pub tight: String,
}

/// Short map captions for resolved attacks, independent of teaching hints.
#[derive(Debug, Deserialize)]
pub struct CombatText {
    pub miss: String,
    pub fumble: String,
    pub deflected: String,
    pub hit: String,
    pub hard: String,
    pub critical: String,
    pub fell: String,
    pub held: String,
    pub freed: String,
    pub graze: String,
    pub light: String,
    pub serious: String,
    pub mortal: String,
}

#[derive(Debug, Deserialize)]
pub struct MagicText {
    pub failed: String,
    pub miscast: String,
    pub reversed: String,
    pub learned: String,
    pub kept: String,
    pub lost: String,
    pub asleep: String,
    pub ally: String,
    pub mended: String,
    pub resisted: String,
    pub blood: String,
    pub dread: String,
    pub attention: String,
    pub offering: String,
    pub years: String,
    pub marks: String,
    pub weakness: String,
    pub darkness: String,
}

#[derive(Debug, Deserialize)]
pub struct PrologueText {
    pub chronicle: String,
    pub chronicle_note: String,
    pub audience: String,
    pub audience_note: String,
    pub back: String,
    pub controls: String,
}

/// One part of the list of keys: rows of a key and what it does.
#[derive(Debug, Deserialize)]
pub struct KeySection {
    pub title: String,
    pub rows: Vec<(String, String)>,
}

/// The headings of the character sheet.
#[derive(Debug, Deserialize)]
pub struct SheetText {
    pub stamina: String,
    pub defence: String,
    pub threshold: String,
    pub nerve: String,
    pub load: String,
    pub initiative: String,
    pub weapon: String,
    pub wounds: String,
    pub perks: String,
    pub no_perks: String,
    pub lessons: String,
    pub said: String,
    pub believed: String,
    pub doubted: String,
    pub retired: String,
}

/// The page that ends an expedition.
#[derive(Debug, Deserialize)]
pub struct DeathText {
    pub title: String,
    pub left: String,
    pub go_on: String,
    pub spared_title: String,
    pub spared_left: String,
    pub spared_go_on: String,
    pub nothing: String,
    pub more: String,
    pub failed: String,
    pub struck: String,
    pub last_hit: String,
    pub finished: String,
    pub bleeding: String,
    pub condition: String,
    pub camp: String,
    pub gate: String,
    pub field: String,
    pub wild: String,
    pub level: String,
    pub mound: String,
    pub inherits: String,
    pub spared: String,
    pub recover: String,
    pub recover_camp: String,
    pub empty: String,
    pub pending: String,
}

#[derive(Debug, Deserialize)]
pub struct HintText {
    pub steps: String,
    pub keys_title: String,
    pub keys_foot: String,
    /// The list of keys, in two columns.
    pub keys: (Vec<KeySection>, Vec<KeySection>),
    pub sheet: SheetText,
    pub death: DeathText,
    pub prologue: PrologueText,
    pub dialogue_controls: String,
    pub divide_controls: String,
    pub dialogue_recorded: String,
    pub magic: MagicText,
    pub combat: CombatText,
    pub pack: PackText,
    pub tips: Vec<String>,
    firsts: Vec<Row>,
}

impl HintText {
    pub fn first(&self, f: First) -> &str {
        self.firsts
            .iter()
            .find(|r| r.id == f.id())
            .map(|r| r.text.as_str())
            .unwrap_or_default()
    }
}

pub fn parse(source: &str) -> Result<HintText, String> {
    let t: HintText = ron::from_str(source).map_err(|e| {
        format!(
            "data/text/hints.ron: line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })?;
    if t.tips.len() != TIPS {
        return Err(format!("data/text/hints.ron: {TIPS} tips are wanted"));
    }
    for f in First::ALL {
        if t.firsts.iter().filter(|r| r.id == f.id()).count() != 1 {
            return Err(format!("data/text/hints.ron: one row for {}", f.id()));
        }
    }
    if t.firsts.len() != First::ALL.len() {
        return Err("data/text/hints.ron: a row for no first time".into());
    }
    Ok(t)
}

static WORDS: OnceLock<HintText> = OnceLock::new();

/// The hints' words.
pub fn words() -> &'static HintText {
    WORDS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/text/hints.ron");
        let built_in = include_str!("../../../data/text/hints.ron");
        let source = if cfg!(debug_assertions) && root.exists() {
            std::fs::read_to_string(&root).unwrap_or_else(|_| built_in.to_string())
        } else {
            built_in.to_string()
        };
        parse(&source).unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

impl World {
    /// What a board of the old diggers says.
    pub fn tip(&self, n: u8) -> &'static str {
        words()
            .tips
            .get(n as usize)
            .map(String::as_str)
            .unwrap_or_default()
    }

    /// Rebuild the old arrangement for save and replay fixtures.
    #[cfg(test)]
    pub(crate) fn lay_old_signs(&mut self) {
        let Some(start) = self.camp.trailhead else {
            return;
        };
        self.spawn_structure(StructureKind::Signpost, start);
        let Some(path) = self.way_to_a_mound(start) else {
            return;
        };
        if path.len() < 8 {
            return;
        }
        let mut laid = 0u8;
        for n in 0..TIPS {
            // Spread from a few steps out to a few steps short.
            let at = 2 + (path.len() - 5) * n / TIPS;
            let on = path[at];
            let beside = Dir8::ALL
                .into_iter()
                .map(|d| on.offset(d.delta().0, d.delta().1))
                .find(|p| {
                    !path.contains(p)
                        && self.is_passable(*p)
                        && self.levels[p.level]
                            .cell(p.x, p.y)
                            .is_some_and(|c| c.structures.is_empty())
                });
            if let Some(p) = beside {
                self.spawn_structure(StructureKind::DiggersTip(laid), p);
                laid += 1;
            }
        }
    }

    /// The walk on the surface from `start` to a cell beside a mound's
    /// mouth: the nearest mound at least `FAR` steps off, so that the
    /// boards stand apart, or the farthest there is.
    #[cfg(test)]
    fn way_to_a_mound(&self, start: GridPos) -> Option<Vec<GridPos>> {
        const FAR: usize = 24;
        let mouths: Vec<GridPos> = self.mounds().iter().map(|(m, _)| *m).collect();
        if mouths.is_empty() {
            return None;
        }
        let l = &self.levels[start.level];
        let index = |p: GridPos| (p.y * l.width + p.x) as usize;
        let mut from = vec![None; (l.width * l.height) as usize];
        let mut steps = vec![0usize; (l.width * l.height) as usize];
        let mut queue = VecDeque::from([start]);
        from[index(start)] = Some(start);
        // Ends beside a mouth, in the order they are reached.
        let mut ends: Vec<GridPos> = Vec::new();
        while let Some(p) = queue.pop_front() {
            if mouths.iter().any(|m| m.is_adjacent(p)) {
                ends.push(p);
            }
            for d in Dir8::ALL {
                let n = p.offset(d.delta().0, d.delta().1);
                if n.x < 0 || n.y < 0 || n.x >= l.width || n.y >= l.height {
                    continue;
                }
                if from[index(n)].is_none() && self.is_passable(n) {
                    from[index(n)] = Some(p);
                    steps[index(n)] = steps[index(p)] + 1;
                    queue.push_back(n);
                }
            }
        }
        let end = ends
            .iter()
            .copied()
            .find(|p| steps[index(*p)] >= FAR)
            .or_else(|| ends.last().copied())?;
        let mut way = vec![end];
        let mut at = end;
        while at != start {
            at = from[index(at)]?;
            way.push(at);
        }
        way.reverse();
        Some(way)
    }

    fn hint_once(&mut self, bit: u32, text: &str, events: &mut Vec<Event>) {
        if self.hints.shown & bit != 0 {
            return;
        }
        self.hints.shown |= bit;
        events.push(Event::Hint(text.to_string()));
    }

    /// After each action: a board beside the looter, and the first times.
    pub(crate) fn hints_settle(&mut self, events: &mut Vec<Event>) {
        if self.over.is_some() || self.region.is_none() {
            return;
        }
        let here = self.player().pos;
        let boards: Vec<u8> = self
            .structures()
            .filter(|(_, s)| !s.gone && s.pos.level == here.level && s.pos.distance(here) <= 1)
            .filter_map(|(_, s)| match s.kind {
                StructureKind::DiggersTip(n) => Some(n),
                _ => None,
            })
            .collect();
        for n in boards {
            let text = self.tip(n);
            self.hint_once(1 << n, text, events);
        }
        for f in self.firsts_now() {
            self.hint_once(f.bit(), words().first(f), events);
        }
    }

    /// The first times that are happening now.
    fn firsts_now(&self) -> Vec<First> {
        let here = self.player().pos;
        let p = self.player();
        let out_of_camp = !self.at_camp();
        let under = out_of_camp && !self.is_open_sky(here.level);
        let mut now = Vec::new();
        if under && self.carried_light().is_none() && self.sight().brightness(here) == 0 {
            now.push(First::Dark);
        }
        let sealed = self.structures().any(|(_, s)| {
            matches!(
                s.kind,
                StructureKind::Capstone
                    | StructureKind::BuriedEntrance
                    | StructureKind::BrickedWall
            ) && !s.gone
                && s.pos.level == here.level
                && s.pos.distance(here) <= 2
                && self.is_visible(s.pos)
        });
        if sealed {
            now.push(First::Sealed);
        }
        let burden = self.burden();
        if self.fight_on {
            // A pit or a grab changes the action. Hauling an overload can
            // take the final point before the guarded step is paid for.
            if p.stamina == 1
                && burden <= crate::carry::Burden::Burdened
                && !p.health.is_down()
                && self.riding().is_none()
                && !self.in_pit()
                && self.held_by().is_none()
                && !self.perk(crate::perk::Perk::Sidestep)
            {
                now.push(First::LastBreath);
            } else {
                now.push(First::Fight);
            }
        }
        if self
            .traps()
            .iter()
            // Blades that swing in the open have a word of their own.
            .filter(|t| t.found && t.is_armed() && !t.kind.is_open_work())
            .any(|t| t.pos.distance(here) <= 6 && self.is_visible(t.pos))
        {
            now.push(First::Trap);
        }
        if self.carried_items().into_iter().any(|i| {
            let item = self.item(i);
            item.contents().is_some() && !item.identified
        }) {
            now.push(First::Glass);
        }
        if !p.health.wounds.is_empty() {
            now.push(First::Wound);
        }
        if out_of_camp && self.is_open_sky(here.level) && crate::light::daylight(self.turn()) == 0 {
            now.push(First::Night);
        }
        // A return journey with loot can make the very same span unsafe.
        // Give one piece of load advice at a time, before stepping out.
        let bridge = under
            && !self.is_span(here)
            && Dir8::ALL.into_iter().any(|d| {
                let (dx, dy) = d.delta();
                let at = here.offset(dx, dy);
                self.is_visible(at) && self.is_span(at)
            });
        if bridge {
            now.push(if burden.can_creep_stone() {
                First::Bridge
            } else {
                First::LoadedBridge
            });
        } else if burden >= crate::carry::Burden::Burdened {
            now.push(First::Load);
        }
        if under
            && self
                .struck_next()
                .iter()
                .any(|p| p.distance(here) <= 6 && self.is_visible(*p))
        {
            now.push(First::Engine);
        }
        now
    }

    /// For the scripted runs: which boards and first times have shown.
    pub fn hints_shown(&self) -> u32 {
        self.hints.shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::Region;

    #[test]
    fn the_words_load() {
        let t = words();
        assert_eq!(t.tips.len(), TIPS);
        for f in First::ALL {
            assert!(!t.first(f).is_empty(), "{}", f.id());
        }
    }

    #[test]
    fn a_last_breath_warning_comes_once_while_a_guarded_step_is_affordable() {
        let mut w = World::from_rows(&["#####", "#.@b#", "#####"], crate::Background::Warrior, 7);
        w.region = Some(Region::new(7));
        let sidestep = crate::perk::Perk::Sidestep;
        assert!(!w.perk(sidestep));
        w.player_mut().stamina = 1;
        assert!(!w.firsts_now().contains(&First::LastBreath));
        w.fight_on = true;
        for stamina in [0, 2] {
            w.player_mut().stamina = stamina;
            assert!(!w.firsts_now().contains(&First::LastBreath));
        }
        w.player_mut().stamina = 1;
        w.in_pit = Some(0);
        assert!(!w.firsts_now().contains(&First::LastBreath));
        w.in_pit = None;
        let foe = w.find(crate::ActorKind::BoneWalker).0 as usize;
        w.actors[foe].grabbing = true;
        assert!(!w.firsts_now().contains(&First::LastBreath));
        w.actors[foe].grabbing = false;
        let bag = w.player_bag().unwrap();
        let current = w.carried_weight();
        let coins = w
            .spawn_item(crate::ItemKind::Coins, crate::ItemLocation::Container(bag))
            .unwrap();
        let allowance = w.carry_limit();
        for weight in [allowance * 2, allowance * 3] {
            w.items[coins.0 as usize].count = (weight - current) * 10;
            assert_eq!(w.carried_weight(), weight);
            assert!(!w.firsts_now().contains(&First::LastBreath));
        }
        w.items[coins.0 as usize].count = 1;
        let mut events = Vec::new();
        w.hints_settle(&mut events);
        w.hints_settle(&mut events);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Hint(s) if s == words().first(First::LastBreath)))
                .count(),
            1
        );
        for _ in 0..sidestep.rating() {
            w.player_mut().character.raise_skill(sidestep.skill());
        }
        assert!(w.perk(sidestep));
        assert!(!w.firsts_now().contains(&First::LastBreath));
    }

    #[test]
    fn an_unburdened_crossing_does_not_spend_the_loaded_return_warning() {
        use crate::{Background, ItemKind, ItemLocation, Tile};
        let mut w = World::from_rows(&["#####", "#.@.#", "#####"], Background::Thief, 7);
        w.region = Some(Region::new(7));
        w.levels[1].set_tile(3, 1, Tile::Span { plank: false });
        w.refresh_sight();
        assert!(w.firsts_now().contains(&First::Bridge));
        w.hints_settle(&mut Vec::new());
        let bag = w.player_bag().unwrap();
        let coins = w
            .spawn_item(ItemKind::Coins, ItemLocation::Container(bag))
            .unwrap();
        w.items[coins.0 as usize].count = (w.carry_limit() + 1) * 10;
        let now = w.firsts_now();
        assert!(now.contains(&First::LoadedBridge));
        assert!(!now.contains(&First::Bridge) && !now.contains(&First::Load));
        let mut events = Vec::new();
        w.hints_settle(&mut events);
        let mask = postcard::to_allocvec(&w.hints).unwrap();
        w.hints = postcard::from_bytes(&mask).unwrap();
        w.hints_settle(&mut events);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Hint(s) if s == words().first(First::LoadedBridge)))
                .count(),
            1
        );
        assert_ne!(w.hints.shown & First::Bridge.bit(), 0);
        assert_eq!(First::Glass.bit(), 1 << 15);
        // A heavy first approach only spends the heavy warning.
        w.hints = Hints::default();
        w.hints_settle(&mut Vec::new());
        assert_eq!(w.hints.shown & First::Bridge.bit(), 0);
        assert_ne!(w.hints.shown & First::LoadedBridge.bit(), 0);
        // A span beyond the edge of the current view cannot give a hint.
        w.player_mut().pos = GridPos::new(1, 15, 15);
        w.levels[1].set_tile(16, 15, Tile::Span { plank: true });
        assert!(!w.firsts_now().contains(&First::LoadedBridge));
    }

    #[test]
    fn the_old_six_boards_and_post_are_absent_on_the_first_field() {
        for seed in [3, 7, 11, 19] {
            boards_in(seed);
        }
    }

    fn boards_in(seed: u64) {
        let mut w = World::new_region_game(
            seed,
            "Ansa",
            crate::background::Background::Thief.character(),
            Some(crate::background::Background::Thief),
            &mut |_| {},
        );
        let standing = |w: &World| {
            w.structures()
                .filter(|(_, s)| {
                    !s.gone
                        && s.pos.level == crate::field::SURFACE
                        && matches!(
                            s.kind,
                            StructureKind::Signpost | StructureKind::DiggersTip(_)
                        )
                })
                .count()
        };
        assert_eq!(standing(&w), 0);
        assert!(!w.by_signpost());
        w.lay_old_signs();
        assert_eq!(standing(&w), TIPS + 1);
        let boards: Vec<_> = w
            .structures()
            .filter_map(|(_, s)| match s.kind {
                StructureKind::DiggersTip(n) => Some((n, s.pos)),
                _ => None,
            })
            .collect();
        assert_eq!(boards.len(), TIPS, "{boards:?}");
        let post = w.camp.trailhead.unwrap();
        // In order along the way: each further from the signpost.
        for pair in boards.windows(2) {
            assert!(pair[0].0 < pair[1].0);
            assert!(pair[0].1.distance(post) <= pair[1].1.distance(post) + 2);
        }
        for (_, at) in &boards {
            assert!(w.is_passable(*at), "a board does not stand in the way");
        }
        // Far enough apart that one is read at a time.
        for (i, (_, a)) in boards.iter().enumerate() {
            for (_, b) in &boards[i + 1..] {
                assert!(a.distance(*b) >= 3, "seed {seed}: {boards:?}");
            }
        }
        w.clear_first_cairn_signs();
        assert_eq!(standing(&w), 0);
        assert_eq!(w.camp.trailhead, Some(post));
        assert!(w.is_passable(post));
        w.player_mut().pos = boards[0].1;
        let mut events = Vec::new();
        w.hints_settle(&mut events);
        assert!(!events
            .iter()
            .any(|e| matches!(e, Event::Hint(t) if t == w.tip(0))));
    }

    #[test]
    fn a_board_and_a_first_time_show_once() {
        let mut w = World::new_region_game(
            3,
            "Ansa",
            crate::background::Background::Thief.character(),
            Some(crate::background::Background::Thief),
            &mut |_| {},
        );
        w.lay_old_signs();
        let (_, board) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::DiggersTip(0))
            .map(|(id, s)| (id, s.pos))
            .unwrap();
        w.player_mut().pos = board;
        let mut events = Vec::new();
        w.hints_settle(&mut events);
        let said: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                Event::Hint(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        assert!(said.iter().any(|t| t == w.tip(0)), "{said:?}");
        let mut again = Vec::new();
        w.hints_settle(&mut again);
        assert!(!again
            .iter()
            .any(|e| matches!(e, Event::Hint(t) if t == w.tip(0))));
        // Removing the boards keeps both the old bit and the first-time words.
        w.clear_first_cairn_signs();
        assert_ne!(w.hints_shown() & 1, 0);
        // A wound, the first time.
        w.player_mut().health.wounds.push(crate::wound::Wound {
            location: crate::wound::Location::Legs,
            severity: crate::wound::Severity::Light,
            treated: false,
        });
        let mut hurt = Vec::new();
        w.hints_settle(&mut hurt);
        assert!(hurt
            .iter()
            .any(|e| matches!(e, Event::Hint(t) if t == words().first(First::Wound))));
        let mut later = Vec::new();
        w.hints_settle(&mut later);
        assert!(!later
            .iter()
            .any(|e| matches!(e, Event::Hint(t) if t == words().first(First::Wound))));
        // Nothing is said in a world with no region round it.
        let mut lone = World::new_practice(
            3,
            "Bera",
            crate::background::Background::Thief.character(),
            Some(crate::background::Background::Thief),
        );
        lone.region = None;
        let mut none = Vec::new();
        lone.hints_settle(&mut none);
        assert!(none.iter().all(|e| !matches!(e, Event::Hint(_))));
        let _ = Region::new(3);
    }
}
