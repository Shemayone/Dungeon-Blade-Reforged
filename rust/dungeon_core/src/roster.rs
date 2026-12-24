//! The special rules of the roster, each one small rule: what lies in
//! wait, what a wound carries, and what ails a looter afterwards.
//!
//! Things that wait are not creatures until they move. A [`Lurk`] is a
//! place where one lies: under the water, on a lintel, among the bones
//! of a niche. Coming beside it gives one Detection roll at Hard; a
//! success shows it for what it is, and a failure lets it strike first,
//! against a flat Defence of 6.

use serde::{Deserialize, Serialize};

use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemKind, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::rules::{Attribute, Skill};
use crate::world::{Event, World};
use crate::wound::{Location, Severity};

/// Something lying in wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lurk {
    pub pos: GridPos,
    pub kind: ActorKind,
    /// It waits for a hand in its niche, not for feet beside it.
    pub in_niche: bool,
    /// The looter has had their one look at it in passing.
    pub glanced: bool,
}

/// Venom in the blood.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poison {
    pub strong: bool,
    /// Turns it has left to run.
    pub left: u32,
    /// Turns since it last acted.
    pub clock: u32,
}

/// Turns a ghoul's touch numbs for.
pub const NUMB_TURNS: u32 = 60;
/// Agility lost to each touch.
pub const NUMB_AGILITY: u8 = 2;
/// Turns a looter numbed to nothing cannot move.
pub const PARALYSED_TURNS: u32 = 10;
/// Weak poison: a point of stamina this often, for this long.
pub const WEAK_EVERY: u32 = 10;
pub const WEAK_TURNS: u32 = 100;
/// Strong poison: a light wound this often, until thrown off.
pub const STRONG_EVERY: u32 = 50;
pub const STRONG_TURNS: u32 = 300;
/// Stamina pool lost to spore lung, and what coughing adds to a step.
pub const SPORE_POOL: i32 = 4;
pub const SPORE_NOISE: i32 = 2;
/// How far spores fly when a patch of mold bursts.
pub const SPORE_RADIUS: u32 = 2;
/// Turns a torch is held to a patch to burn it away.
pub const BURN_MOLD_TURNS: u32 = 3;

/// What a flame held to goods takes with the mold.
pub fn burns_away(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Scroll
            | ItemKind::SpellScroll
            | ItemKind::ArcaneSpellbook
            | ItemKind::BloodSpellbook
            | ItemKind::NecromancySpellbook
            | ItemKind::LinenBoots
            | ItemKind::LinenTunic
            | ItemKind::Bandage
            | ItemKind::FamilyPapers
            | ItemKind::GraveCloth
    )
}

impl World {
    /// Places where something lies in wait.
    pub fn lurks(&self) -> &[Lurk] {
        &self.lurks
    }

    /// Goods with grave mold on them, by where they lie.
    pub fn molds(&self) -> &[GridPos] {
        &self.molds
    }

    pub(crate) fn add_lurk(&mut self, pos: GridPos, kind: ActorKind, in_niche: bool) {
        self.lurks.push(Lurk {
            pos,
            kind,
            in_niche,
            glanced: false,
        });
    }

    /// A free tile for something to come out onto: its own place, or
    /// the nearest beside the looter.
    fn rising_place(&self, at: GridPos) -> Option<GridPos> {
        let here = self.player().pos;
        if self.creature_can_enter(at) && at != here {
            return Some(at);
        }
        Dir8::ALL
            .into_iter()
            .map(|d| here.offset(d.delta().0, d.delta().1))
            .filter(|p| self.creature_can_enter(*p))
            .min_by_key(|p| p.distance(at))
    }

    /// Brings a lurker out. Seen first it only rises; unseen it strikes.
    fn lurker_out(&mut self, n: usize, seen_first: bool, events: &mut Vec<Event>) {
        let lurk = self.lurks.remove(n);
        let Some(at) = self.rising_place(lurk.pos) else {
            return;
        };
        let Some(id) = self.spawn_actor(lurk.kind, at) else {
            return;
        };
        let now = self.time;
        let target = self.player().pos;
        let actor = &mut self.actors[id.0 as usize];
        actor.revealed = true;
        actor.mind.state = State::Hunting;
        actor.mind.seen_at = now;
        actor.mind.last_known = Some(target);
        actor.mind.home = lurk.pos;
        events.push(Event::Spotted(id));
        let name = lurk.kind.name();
        if seen_first {
            events.push(Event::Message(match lurk.kind {
                ActorKind::BogDead => format!(
                    "Bubbles break the water ahead. Something is lying under it: a {name}. It rises now it is seen."
                ),
                ActorKind::CryptSpider => format!(
                    "There is something pale flat against the stone overhead: a {name}. It drops, and you are ready for it."
                ),
                _ => format!(
                    "There is no dust on these bones. One of the dead in the wall is a {name}, and it knows you know."
                ),
            }));
            return;
        }
        events.push(Event::Message(match lurk.kind {
            ActorKind::BogDead => {
                format!("The water beside you heaves. A {name} comes up out of it with its hands out.")
            }
            ActorKind::CryptSpider => {
                format!("Something drops on you from above: a {name}.")
            }
            _ => format!("A hand closes on your arm from among the bones. A {name} drags itself out of the wall."),
        }));
        // Surprised: a flat Defence of 6, and it strikes before anything.
        if at.is_adjacent(target) {
            self.surprised = true;
            self.creature_attack(id, true, events);
            self.surprised = false;
        }
    }

    /// What a step brings the looter beside. One Detection roll at Hard
    /// for each thing lying in wait within a tile.
    pub(crate) fn pass_lurks(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        loop {
            let near = self.lurks.iter().position(|l| {
                !l.in_niche && l.pos.level == here.level && l.pos.distance(here) <= 1
            });
            let Some(n) = near else {
                return;
            };
            let seen = self.notice_lurk(events);
            self.lurker_out(n, seen, events);
            if self.over.is_some() {
                return;
            }
        }
    }

    fn notice_lurk(&mut self, events: &mut Vec<Event>) -> bool {
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        if self.sight().brightness(self.player().pos) <= crate::light::DIM_LIGHT {
            modifiers.push(Modifier::new("poor light", -1));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Detection,
            Difficulty::Hard,
            modifiers,
        );
        let seen = result.success;
        if seen {
            events.push(Event::Check(result));
        }
        seen
    }

    /// A hand among goods: wakes what waits in a niche there and bursts
    /// any mold on them.
    pub(crate) fn touch_goods(&mut self, at: GridPos, events: &mut Vec<Event>) {
        if let Some(n) = self.lurks.iter().position(|l| l.in_niche && l.pos == at) {
            // A tool in the hand goes in first, and takes the ambush.
            let probing = [ItemKind::Crowbar, ItemKind::Shovel, ItemKind::Pickaxe]
                .into_iter()
                .any(|k| self.holds(k));
            let seen = probing || self.notice_lurk(events);
            if probing {
                events.push(Event::Message(
                    "You probe the niche with the tool first. Something in there takes hold of it."
                        .into(),
                ));
            }
            self.lurker_out(n, seen, events);
        }
        if let Some(n) = self.molds.iter().position(|m| *m == at) {
            self.molds.remove(n);
            self.burst_mold(at, events);
        }
    }

    /// Whether the looter has a kind of thing in a hand.
    pub(crate) fn holds(&self, kind: ItemKind) -> bool {
        use crate::entity::EquipSlot;
        [EquipSlot::MainHand, EquipSlot::OffHand]
            .into_iter()
            .filter_map(|s| self.player().equipment[s.index()])
            .any(|i| self.item(i).kind == kind)
    }

    /// Spores, two tiles every way. Brawn at Hard or spore lung.
    pub(crate) fn burst_mold(&mut self, at: GridPos, events: &mut Vec<Event>) {
        events.push(Event::Message(
            "The bright patch on the goods bursts under your hand into a cloud of spores.".into(),
        ));
        if self.player().pos.distance(at) > SPORE_RADIUS {
            return;
        }
        self.breathe_spores(events);
    }

    /// A cloud of spores round the looter: Brawn at Hard or spore lung.
    pub(crate) fn breathe_spores(&mut self, events: &mut Vec<Event>) {
        if self.player().health.spore_lung {
            return;
        }
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Brawn,
            Difficulty::Hard,
            Vec::new(),
        );
        let held = result.success;
        events.push(Event::Check(result));
        if held {
            events.push(Event::Message(
                "You hold your breath and get clear of it.".into(),
            ));
            return;
        }
        let p = self.player_mut();
        p.health.spore_lung = true;
        p.stamina = p.stamina.min(p.stamina_max());
        self.last_harm = "grave mold in the lungs".into();
        events.push(Event::Message(format!(
            "You breathe it in. Spore lung: your stamina pool is {SPORE_POOL} smaller and you cough at every step, until a healer sees to it."
        )));
    }

    /// Whether goods at a place have mold on them that a torch would
    /// burn away.
    pub fn mold_at(&self, at: GridPos) -> bool {
        self.molds.contains(&at)
    }

    /// Holds a flame to a patch of mold: three turns, and it is gone.
    pub(crate) fn burn_mold(&mut self, at: GridPos, events: &mut Vec<Event>) -> u32 {
        if !self.mold_at(at) || !self.player().pos.is_adjacent(at) {
            events.push(Event::Message("There is no mold in reach.".into()));
            return 0;
        }
        if self.carried_light().is_none() {
            events.push(Event::Message(
                "It wants a flame held to it, and you have none lit.".into(),
            ));
            return 0;
        }
        self.molds.retain(|m| *m != at);
        self.scorched.push(at);
        crate::noise::cue(events, crate::noise::Sound::MoldPuff, at);
        // What is already lying there burns now; what is still under a
        // lid is found burnt when the lid comes off.
        let burnt: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| burns_away(i.kind))
            .filter(|(_, i)| match i.location {
                crate::entity::ItemLocation::Ground(p) => p == at,
                crate::entity::ItemLocation::Container(c) => self
                    .structures
                    .iter()
                    .any(|st| st.pos == at && st.container == Some(c)),
                _ => false,
            })
            .map(|(n, _)| crate::entity::ItemId(n as u32))
            .collect();
        for id in &burnt {
            self.destroy_item(*id);
        }
        events.push(Event::Message(if burnt.is_empty() {
            "You hold the flame to the patch until it blackens and curls away. Linen or parchment under it would not have lived through that.".into()
        } else {
            "You hold the flame to the patch until it blackens and curls away, and what was linen or parchment under it goes with it.".into()
        }));
        BURN_MOLD_TURNS * 100
    }

    // ---- what a wound carries ------------------------------------------

    /// The extra a creature's wound brings with it.
    pub(crate) fn wound_effects(&mut self, from: ActorKind, events: &mut Vec<Event>) {
        let Some(stats) = from.stats() else {
            return;
        };
        if stats.traits.numbing {
            self.numb(events);
        }
        if stats.traits.drains {
            let p = self.player_mut();
            p.health.drained += 1;
            p.stamina = (p.stamina - crate::guardian::DRAIN_STAMINA)
                .min(p.stamina_max())
                .max(0);
            events.push(Event::Message(
                "The cold of it goes into the wound and takes your strength with it: 2 stamina, and a point of your pool until you have slept at camp.".into(),
            ));
        }
        if stats.traits.venom {
            let here = self.player().pos;
            let deep = self.district_at(here).is_some_and(|d| d.tier >= 3);
            self.poison(deep, events);
        }
    }

    /// A ghoul's touch: 2 off Agility for 60 turns, and at nothing the
    /// looter cannot move for 10.
    pub(crate) fn numb(&mut self, events: &mut Vec<Event>) {
        let p = self.player_mut();
        let was = *p
            .health
            .agility_was
            .get_or_insert(p.character.attribute(Attribute::Agility));
        p.health.numb.push(NUMB_TURNS);
        let lost = p.health.numb.len() as u8 * NUMB_AGILITY;
        let now = was.saturating_sub(lost);
        p.character.force_attribute(Attribute::Agility, now);
        if now == 0 && p.health.paralysed == 0 {
            p.health.paralysed = PARALYSED_TURNS;
            events.push(Event::Message(format!(
                "The cold of its touch reaches your spine. You cannot move: paralysed for {PARALYSED_TURNS} turns."
            )));
        } else {
            events.push(Event::Message(format!(
                "Its touch numbs: Agility {now} (was {was}) for {NUMB_TURNS} turns."
            )));
        }
    }

    /// Venom: weak, or strong. Strong takes the place of weak.
    pub(crate) fn poison(&mut self, strong: bool, events: &mut Vec<Event>) {
        // The weak venoms of the upper tiers do not take an iron gut.
        if !strong && self.perk(crate::perk::Perk::IronGut) {
            events.push(Event::Message(crate::perk::words().say("iron_gut", &[])));
            return;
        }
        let health = &mut self.player_mut().health;
        if health.poison.is_some_and(|p| p.strong || !strong) {
            // More of the same only keeps it going.
            if let Some(p) = &mut health.poison {
                p.left = if p.strong { STRONG_TURNS } else { WEAK_TURNS };
            }
            return;
        }
        health.poison = Some(Poison {
            strong,
            left: if strong { STRONG_TURNS } else { WEAK_TURNS },
            clock: 0,
        });
        events.push(Event::Message(
            if strong {
                "It burns, and the burning spreads. Strong poison: it will wound you until you throw it off."
            } else {
                "It burns going in. Weak poison: it will sap your strength for a while."
            }
            .into(),
        ));
    }

    /// One turn of everything that ails the looter beyond their wounds.
    pub(crate) fn ail(&mut self, events: &mut Vec<Event>) {
        // Numbness wears off a touch at a time.
        let p = self.player_mut();
        if !p.health.numb.is_empty() {
            for left in &mut p.health.numb {
                *left -= 1;
            }
            let before = p.health.numb.len();
            p.health.numb.retain(|left| *left > 0);
            if p.health.numb.len() != before {
                if let Some(was) = p.health.agility_was {
                    let lost = p.health.numb.len() as u8 * NUMB_AGILITY;
                    p.character
                        .force_attribute(Attribute::Agility, was.saturating_sub(lost));
                }
                if p.health.numb.is_empty() {
                    p.health.agility_was = None;
                    events.push(Event::Message("Feeling comes back into your limbs.".into()));
                }
            }
        }
        if p.health.paralysed > 0 {
            p.health.paralysed -= 1;
            if p.health.paralysed == 0 {
                events.push(Event::Message("You can move again.".into()));
            }
        }
        let Some(mut poison) = p.health.poison else {
            return;
        };
        poison.clock += 1;
        poison.left = poison.left.saturating_sub(1);
        let every = if poison.strong {
            STRONG_EVERY
        } else {
            WEAK_EVERY
        };
        if poison.clock >= every {
            poison.clock = 0;
            // Brawn, each time it would act, to throw it off.
            let character = self.player().character.clone();
            let difficulty = if poison.strong {
                Difficulty::Hard
            } else {
                Difficulty::Standard
            };
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Brawn,
                difficulty,
                Vec::new(),
            );
            if result.success {
                events.push(Event::Check(result));
                events.push(Event::Message("You have thrown the poison off.".into()));
                self.player_mut().health.poison = None;
                return;
            }
            if poison.strong {
                events.push(Event::Message(
                    "The poison works in you: a light wound.".into(),
                ));
                self.last_harm = "poison".into();
                self.add_wound(Location::Body, Severity::Light, events);
            } else {
                let p = self.player_mut();
                p.stamina = (p.stamina - 1).max(0);
            }
        }
        if poison.left == 0 {
            events.push(Event::Message("The poison has run its course.".into()));
            self.player_mut().health.poison = None;
        } else if self.player().health.poison.is_some() {
            self.player_mut().health.poison = Some(poison);
        }
    }

    // ---- what creatures do ---------------------------------------------

    /// A beetle beside a tied rope gnaws it through, one time in six.
    pub(crate) fn chew_rope(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let at = self.actor(id).pos;
        let rope = self.structures().find_map(|(sid, st)| {
            (self.rope_at(sid)
                && matches!(st.kind, StructureKind::Shaft | StructureKind::ShaftFoot)
                && st.pos.level == at.level
                && st.pos.distance(at) <= 1)
                .then_some(sid)
        });
        let Some(rope) = rope else {
            return;
        };
        if self.play_rng.range(1, 6) != 1 {
            return;
        }
        self.cut_rope(rope);
        let name = self.actor(id).kind.name();
        events.push(Event::Message(if self.is_visible(at) {
            format!("The {name} has chewed through your rope. It falls slack.")
        } else {
            "Somewhere a rope parts and falls.".to_string()
        }));
    }

    /// Where a flanker steps to come at the looter from a side none of
    /// its kind is on: a free tile beside both it and the looter, as far
    /// from its fellows as there is.
    pub(crate) fn flank_step(&self, id: ActorId) -> Option<GridPos> {
        let me = self.actor(id);
        let player = self.player().pos;
        if me.pos.level != player.level || me.pos.distance(player) != 2 {
            return None;
        }
        let fellows: Vec<GridPos> = self
            .actors()
            .filter(|(other, a)| {
                *other != id && a.alive && a.kind == me.kind && a.pos.is_adjacent(player)
            })
            .map(|(_, a)| a.pos)
            .collect();
        if fellows.is_empty() {
            return None;
        }
        Dir8::ALL
            .into_iter()
            .map(|d| me.pos.offset(d.delta().0, d.delta().1))
            .filter(|p| p.is_adjacent(player) && self.creature_can_enter(*p))
            .max_by_key(|p| fellows.iter().map(|f| f.distance(*p)).min().unwrap_or(0))
    }

    /// Whether a creature that goes to light has one to go to: the
    /// looter's own, or the place they stand in being lit.
    pub(crate) fn light_to_go_to(&self) -> bool {
        self.carried_light().is_some() || self.sight().brightness(self.player().pos) > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::{EquipSlot, ItemLocation};
    use crate::tile::Tile;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall() -> World {
        let rows: &[&str] = &[
            "###########",
            "#.........#",
            "#@........#",
            "#.........#",
            "###########",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        w.no_wandering = true;
        w.refresh_sight();
        w
    }

    fn light_up(w: &mut World) {
        let bag = w.player_bag().expect("a bag");
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Container(bag))
            .expect("room for a torch");
        if let (Some(_), Some(left)) = (
            w.player().equipment[EquipSlot::MainHand.index()],
            w.player().equipment[EquipSlot::OffHand.index()],
        ) {
            w.destroy_item(left);
        }
        for slot in [EquipSlot::OffHand, EquipSlot::MainHand] {
            if w.player().equipment[slot.index()].is_none() {
                assert!(w.equip(torch, slot));
                break;
            }
        }
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
    }

    fn said(events: &[Event], what: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(what)))
    }

    #[test]
    fn every_creature_of_the_roster_has_a_row_in_its_tier_band() {
        for kind in ActorKind::CREATURES {
            let s = kind
                .stats()
                .unwrap_or_else(|| panic!("{kind:?} has no row"));
            assert!((1..=5).contains(&s.tier), "{kind:?}");
            assert!(s.group.0 >= 1 && s.group.0 <= s.group.1, "{kind:?}");
            assert_eq!(
                ActorKind::from_id(&kind.name().replace([' ', '-'], "_")),
                Some(kind)
            );
            // The dead never check morale; the living and vermin do.
            use crate::combat::Family;
            match s.family {
                Family::Risen | Family::Spirit | Family::Construct => {
                    assert!(s.morale.is_none(), "{kind:?} checks morale")
                }
                Family::Living | Family::Vermin | Family::Beast => {
                    assert!(
                        s.morale.is_some() || kind == ActorKind::BloodBound,
                        "{kind:?}"
                    )
                }
            }
        }
    }

    #[test]
    fn a_ghouls_touch_numbs_and_enough_of_it_paralyses() {
        let mut w = hall();
        let mut events = Vec::new();
        let was = w.player().character.attribute(Attribute::Agility);
        w.numb(&mut events);
        assert_eq!(
            w.player().character.attribute(Attribute::Agility),
            was - NUMB_AGILITY
        );
        assert!(said(&events, "numbs"));
        // It wears off after sixty turns.
        for _ in 0..NUMB_TURNS {
            w.ail(&mut events);
        }
        assert_eq!(w.player().character.attribute(Attribute::Agility), was);
        assert!(said(&events, "Feeling comes back"));
        // Touch after touch takes it to nothing.
        let mut events = Vec::new();
        for _ in 0..was.div_ceil(NUMB_AGILITY) {
            w.numb(&mut events);
        }
        assert_eq!(w.player().character.attribute(Attribute::Agility), 0);
        assert_eq!(w.player().health.paralysed, PARALYSED_TURNS);
        let here = w.player().pos;
        let events = w.perform(Action::Move(Dir8::E));
        assert!(said(&events, "cannot move"), "{events:?}");
        assert_eq!(w.player().pos, here);
    }

    #[test]
    fn weak_poison_saps_stamina_and_runs_its_course() {
        let mut lost = 0;
        let mut ended_early = 0;
        for seed in 0..40 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            w.poison(false, &mut events);
            assert!(said(&events, "Weak poison"));
            let before = w.player().stamina;
            let mut turns = 0;
            while w.player().health.poison.is_some() {
                w.ail(&mut events);
                turns += 1;
                assert!(turns <= WEAK_TURNS);
            }
            lost += before - w.player().stamina;
            ended_early += (turns < WEAK_TURNS) as u32;
            assert!(before - w.player().stamina <= (WEAK_TURNS / WEAK_EVERY) as i32);
        }
        assert!(lost > 0, "poison never cost anything");
        assert!(ended_early > 0, "nobody ever threw it off");
    }

    #[test]
    fn strong_poison_wounds_until_thrown_off() {
        let mut wounds = 0;
        for seed in 0..40 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            w.poison(false, &mut events);
            w.poison(true, &mut events);
            assert!(w.player().health.poison.is_some_and(|p| p.strong));
            for _ in 0..STRONG_EVERY {
                w.ail(&mut events);
            }
            wounds += w.player().health.wounds.len();
        }
        assert!(wounds > 0 && wounds < 40, "{wounds} wounded of 40");
    }

    #[test]
    fn a_bogwalker_starts_visible_and_can_range_far_from_water() {
        let kind = ActorKind::Bogwalker;
        let walker = crate::actor::Actor::new(kind, GridPos::new(0, 5, 5), 0);
        assert!(walker.revealed);
        assert_eq!(walker.mind.state, crate::ai::State::Idle);
        let stats = kind.stats().unwrap();
        assert_eq!(
            (stats.family, stats.tier),
            (crate::combat::Family::Risen, 1)
        );
        assert!(walker.speed() < ActorKind::Looter.speed());
        assert!(stats.sight < stats.sight_of_light);
        assert_eq!(stats.traits.water_bound, 0);
        assert!(!stats.traits.lurks && !stats.traits.stairs && !stats.grabs);
        assert!(ActorKind::BogDead.stats().unwrap().traits.water_bound > 0);
    }

    #[test]
    fn the_bog_dead_rises_beside_whoever_wades_close() {
        let mut struck = 0;
        let mut seen_first = 0;
        for seed in 0..30 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            w.levels[1].set_tile(4, 2, Tile::Water { deep: false });
            w.add_lurk(at(4, 2), ActorKind::BogDead, false);
            // Two steps away nothing shows.
            let events = w.perform(Action::Move(Dir8::E));
            assert_eq!(w.lurks().len(), 1, "{events:?}");
            assert!(w.actors().count() == 1);
            let events = w.perform(Action::Move(Dir8::E));
            assert!(w.lurks().is_empty());
            let it = w
                .actors()
                .find(|(_, a)| a.kind == ActorKind::BogDead)
                .expect("it rose");
            assert_eq!(it.1.mind.state, State::Hunting);
            if said(&events, "Bubbles") {
                seen_first += 1;
                // Nothing is rolled against a looter who saw it coming,
                // until its own turn comes.
            } else {
                assert!(said(&events, "comes up out of it"), "{events:?}");
                assert!(events.iter().any(|e| matches!(e, Event::Attack(_))));
                struck += 1;
            }
        }
        assert!(struck > 0, "it never got its strike in");
        assert!(seen_first > 0, "Detection never saw the bubbles");
    }

    #[test]
    fn a_niche_lurker_takes_the_tool_of_whoever_probes_first() {
        let rows: &[&str] = &["#####", "#@..#", "#####"];
        let mut w = World::from_rows(rows, Background::Gravedigger, 3);
        w.no_wandering = true;
        let niche = w.spawn_structure(StructureKind::Niche, at(1, 0));
        w.add_lurk(at(1, 0), ActorKind::NicheLurker, true);
        assert!(w.holds(ItemKind::Pickaxe) || w.holds(ItemKind::Shovel));
        let mut events = Vec::new();
        w.rummage(niche, &mut events);
        assert!(said(&events, "probe the niche"), "{events:?}");
        assert!(!events.iter().any(|e| matches!(e, Event::Attack(_))));
        assert!(w.actors().any(|(_, a)| a.kind == ActorKind::NicheLurker));
        assert!(w.lurks().is_empty());
    }

    #[test]
    fn a_bare_hand_in_a_lurkers_niche_is_grabbed_more_often_than_not() {
        let mut held = 0;
        for seed in 0..30 {
            let rows: &[&str] = &["#####", "#@..#", "#####"];
            let mut w = World::from_rows(rows, Background::Thief, 3);
            w.no_wandering = true;
            w.play_rng = crate::rng::Rng::new(seed);
            for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
                if let Some(item) = w.player().equipment[slot.index()] {
                    w.destroy_item(item);
                }
            }
            let niche = w.spawn_structure(StructureKind::Niche, at(1, 0));
            w.add_lurk(at(1, 0), ActorKind::NicheLurker, true);
            let mut events = Vec::new();
            w.rummage(niche, &mut events);
            held += w.held_by().is_some() as u32;
        }
        assert!(held >= 10, "held {held} times of 30");
    }

    #[test]
    fn grave_mold_bursts_under_a_hand_and_burns_under_a_torch() {
        let mut sick = 0;
        for seed in 0..30 {
            let rows: &[&str] = &["#####", "#@..#", "#####"];
            let mut w = World::from_rows(rows, Background::Thief, 3);
            w.no_wandering = true;
            w.play_rng = crate::rng::Rng::new(seed);
            let chest = w.spawn_structure(StructureKind::Chest, at(2, 1));
            w.molds.push(at(2, 1));
            let pool = w.player().stamina_max();
            let mut events = Vec::new();
            w.touch_goods(w.structure(chest).pos, &mut events);
            assert!(said(&events, "bursts"));
            assert!(w.molds().is_empty());
            if w.player().health.spore_lung {
                sick += 1;
                assert_eq!(w.player().stamina_max(), pool - SPORE_POOL);
            }
        }
        assert!(sick > 10 && sick < 30, "{sick} of 30 breathed it in");

        let rows: &[&str] = &["#####", "#@..#", "#####"];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        w.molds.push(at(2, 1));
        let mut events = Vec::new();
        assert_eq!(w.burn_mold(at(2, 1), &mut events), 0);
        assert!(said(&events, "you have none lit"));
        light_up(&mut w);
        // Linen in the chest goes with the mold; silver does not, and
        // nothing of linen is found there afterwards either.
        let chest = w.spawn_structure(StructureKind::Chest, at(2, 1));
        w.stock(
            chest,
            vec![
                crate::loot::Find::plain(ItemKind::LinenTunic),
                crate::loot::Find::plain(ItemKind::Coins),
            ],
        );
        let target = crate::world::InteractionTarget::Structure(chest);
        assert!(w
            .interactions_at(at(2, 1))
            .contains(&(target, crate::world::Interaction::BurnMold)));
        let before = w.time();
        w.perform(crate::action::Action::Interact(
            target,
            crate::world::Interaction::BurnMold,
        ));
        assert_eq!(w.time() - before, u64::from(BURN_MOLD_TURNS * 100));
        assert!(w.molds().is_empty());
        let inside = w.structure(chest).container.unwrap();
        let kinds: Vec<_> = w
            .container(inside)
            .items()
            .into_iter()
            .map(|(i, _, _)| w.item(i).kind)
            .collect();
        assert_eq!(kinds, vec![ItemKind::Coins]);
        w.stock(chest, vec![crate::loot::Find::plain(ItemKind::Scroll)]);
        assert_eq!(w.container(inside).items().len(), 1);
    }

    #[test]
    fn a_second_ghoul_comes_round_to_another_side() {
        let mut w = hall();
        w.player_mut().pos = at(5, 2);
        let first = w.spawn_actor(ActorKind::Ghoul, at(4, 2)).unwrap();
        let second = w.spawn_actor(ActorKind::Ghoul, at(3, 2)).unwrap();
        let _ = first;
        let step = w.flank_step(second).expect("a side to come round to");
        assert!(step.is_adjacent(w.player().pos));
        assert!(step.is_adjacent(at(3, 2)));
        // Not shoulder to shoulder in front: up or down a row.
        assert_ne!(step.y, 2);
        // Alone, a ghoul just comes on.
        let mut w = hall();
        w.player_mut().pos = at(5, 2);
        let lone = w.spawn_actor(ActorKind::Ghoul, at(3, 2)).unwrap();
        assert_eq!(w.flank_step(lone), None);
    }

    #[test]
    fn a_beetle_ignores_a_looter_in_the_dark_and_comes_to_a_light() {
        let mut w = hall();
        let beetle = w.spawn_actor(ActorKind::GraveBeetle, at(6, 2)).unwrap();
        for _ in 0..10 {
            w.perform(Action::Wait);
        }
        assert_ne!(w.actor(beetle).mind.state, State::Hunting);
        light_up(&mut w);
        for _ in 0..6 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.actor(beetle).mind.state, State::Hunting);
    }

    #[test]
    fn an_antidote_ends_the_poison() {
        let mut w = hall();
        let mut events = Vec::new();
        w.poison(false, &mut events);
        assert!(w.player().health.poison.is_some());
        // Nothing to drink: the poison stays.
        w.perform(crate::action::Action::Treat);
        assert!(w.player().health.poison.is_some());
        let pack = w.player_bag().expect("a pack");
        w.put(
            crate::loot::Find::plain(ItemKind::Antidote),
            crate::entity::ItemLocation::Container(pack),
        )
        .expect("room in the pack");
        let events = w.perform(crate::action::Action::Treat);
        assert!(said(&events, "antidote"));
        assert!(w.player().health.poison.is_none());
        assert!(w.best_tool(ItemKind::Antidote).is_none());
    }
}
