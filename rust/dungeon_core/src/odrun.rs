//! The dead master of melee: she who taught Varashi's teacher.
//!
//! Nobody living takes Melee or Dodge past what Varashi knows. Once the
//! looter has learned that much, Varashi names the woman it all comes
//! from. She went into a barrow alone and is still on guard in it. The
//! looter finds out which one, puts her down, and has her bones and her
//! sword: the hedge witch can bring her back, for silver and for breath
//! that the looter never gets back, or she can be laid in a grave, and
//! then nobody teaches it.
//!
//! All of it goes with the camp, and she stays in it for the looters who
//! come after. Numbers are in `data/odrun.ron`, words in
//! `data/text/odrun.ron` and in `talk` of `data/text/leads.ron`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::dialogue::{Dialogue, Next, Portrait, Reply};
use crate::entity::{ItemId, ItemKind, ItemLocation, Quality, StructureKind};
use crate::gen::MoundState;
use crate::geom::GridPos;
use crate::leads::{Lead, LeadPin, Place};
use crate::remains::Named;
use crate::talk::{Does, If, Who};
use crate::tomb::PieceText;
use crate::world::{Event, World};

/// How far it has come with her.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Master {
    /// Nobody has spoken of her.
    #[default]
    Unasked,
    /// Varashi has.
    Asked,
    /// The mound is known, and she stands in it.
    Marked,
    /// She has fallen, and what is left of her is the looter's to carry.
    Down,
    /// The witch is at work until morning.
    Rite,
    /// She lives in camp.
    Home,
    /// She lies in a grave.
    Buried,
}

/// Her place in the camp's memory.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Odrun {
    stage: Master,
    place: Option<Place>,
    /// The day she sits up.
    until: u32,
    /// This looter gave the breath she has.
    breath: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    hill: u32,
    raise: u32,
    breath: i32,
    tier: u8,
    buried: i8,
    sword: Quality,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        ron::from_str(include_str!("../../../data/odrun.ron"))
            .unwrap_or_else(|e| panic!("data/odrun.ron: {e}"))
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    title: String,
    giver: String,
    pin: String,
    steps: BTreeMap<Master, String>,
    lies_in: String,
    falls: String,
    stirs: String,
    home: String,
    laid: String,
    sword: PieceText,
    sword_not_sold: String,
    place: String,
    greetings: BTreeMap<String, String>,
}

fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        let t: Text = ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/odrun.ron"
        )))
        .unwrap_or_else(|e| panic!("data/text/odrun.ron: {e}"));
        assert_eq!(t.steps.len(), 6, "every step but the first");
        assert_eq!(t.greetings.len(), 3);
        t
    })
}

/// Her sword, as `Item::piece` names it.
const SWORD: &str = "odruns_sword";

pub(crate) fn piece_text(id: &str) -> Option<&'static PieceText> {
    (id == SWORD).then(|| &text().sword)
}

/// What the log says when she sees the looter, and when she is beaten.
pub(crate) fn stirs() -> &'static str {
    &text().stirs
}

pub(crate) fn falls() -> &'static str {
    &text().falls
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    pub fn master(&self) -> Master {
        self.odrun.stage
    }

    /// The mound she stands in, for as long as she does.
    pub(crate) fn odrun_place(&self) -> Option<Place> {
        self.odrun
            .place
            .filter(|_| self.odrun.stage == Master::Marked)
    }

    fn odruns_sword(&self) -> Option<ItemId> {
        self.carried_items()
            .into_iter()
            .find(|i| self.is_odruns_sword(*i))
    }

    fn is_odruns_sword(&self, id: ItemId) -> bool {
        self.item(id).piece.as_deref() == Some(SWORD)
    }

    pub(crate) fn odrun_not_sold(&self, id: ItemId) -> Option<&'static str> {
        self.is_odruns_sword(id)
            .then(|| text().sword_not_sold.as_str())
    }

    // ---- what is asked and paid -------------------------------------------

    pub(crate) fn odrun_condition(&self, c: &If) -> bool {
        match c {
            If::Master(any) => any.contains(&self.odrun.stage),
            If::HerBones => self.carries_bones_of(Named::Odrun).is_some(),
            If::HerSword => self.odruns_sword().is_some(),
            If::NoHerSword => self.odruns_sword().is_none(),
            If::HerBreath => self.odrun.breath,
            If::FighterLost => self.fighter_dead(),
            If::FighterLives => !self.fighter_dead(),
            _ => false,
        }
    }

    pub(crate) fn odrun_price(&self, does: Does) -> Option<u32> {
        match does {
            Does::OdrunHillPaid => Some(rules().hill * 10),
            Does::OdrunRaise => Some(rules().raise * 10),
            _ => None,
        }
    }

    pub(crate) fn odrun_refusal(&self, does: Does) -> Option<String> {
        matches!(does, Does::OdrunHill | Does::OdrunHillPaid)
            .then(|| self.odrun_mound().is_none())?
            .then(|| crate::leads::text().no_grave.clone())
    }

    pub(crate) fn odrun_deed(&mut self, does: Does, events: &mut Vec<Event>) {
        let price = self.odrun_price(does).unwrap_or(0);
        match does {
            Does::OdrunAsk => self.odrun.stage = Master::Asked,
            Does::OdrunHill | Does::OdrunHillPaid => {
                if let Some(place) = self.lay_odrun() {
                    if self.pay(price, events) && price > 0 {
                        events.push(Event::Paid);
                    }
                    self.odrun.place = Some(place);
                    self.odrun.stage = Master::Marked;
                }
            }
            Does::OdrunRaise => {
                let (bones, sword) = (self.carries_bones_of(Named::Odrun), self.odruns_sword());
                let (Some(bones), Some(sword)) = (bones, sword) else {
                    return;
                };
                if !self.pay(price, events) {
                    return;
                }
                events.push(Event::Paid);
                self.destroy_item(bones);
                self.destroy_item(sword);
                self.odrun.stage = Master::Rite;
                self.odrun.until = self.day() + 1;
                self.odrun.breath = true;
                self.odrun_breath();
            }
            _ => {}
        }
    }

    // ---- under the hill ----------------------------------------------------

    /// The mound she went into: of about the right depth, and one that
    /// nothing else of the looter's lies in.
    fn odrun_mound(&self) -> Option<(usize, usize)> {
        let taken = self.sought_mounds();
        self.mound_for(1, |m| {
            let info = self.mound_info.get(m)?;
            let shut = matches!(self.mounds[m].1, MoundState::Buried | MoundState::Collapsed);
            if shut || info.lair || taken.contains(&(m as u16)) {
                return None;
            }
            Some(u32::from(info.tier.abs_diff(rules().tier)))
        })
    }

    fn lay_odrun(&mut self) -> Option<Place> {
        let (m, room) = self.odrun_mound()?;
        let at = self.coffin_spot(room, 1)?;
        let id = self.spawn_actor(ActorKind::HalfHand, at)?;
        self.actors[id.0 as usize].revealed = true;
        Some(Place {
            slot: self.here_slot(),
            mound: m as u16,
        })
    }

    /// She is down: her bones lie where she stood, and her sword on them.
    pub(crate) fn odrun_falls(&mut self, at: GridPos) {
        let body = self.spawn_structure(StructureKind::Remains, at);
        self.name_remains(body, Named::Odrun);
        if let Some(id) =
            self.spawn_item_with(ItemKind::Sword, ItemLocation::Ground(at), rules().sword)
        {
            let sword = &mut self.items[id.0 as usize];
            sword.piece = Some(SWORD.into());
            sword.notable = true;
        }
        self.odrun.stage = Master::Down;
    }

    /// Somebody's bones have been laid in a grave.
    pub(crate) fn odrun_laid(&mut self, who: Option<Named>, events: &mut Vec<Event>) {
        if who == Some(Named::Odrun) && self.odrun.stage == Master::Down {
            self.odrun.stage = Master::Buried;
            self.change_mood(rules().buried);
            say(events, &text().laid);
        }
    }

    /// Somebody's bones have been taken up out of one again.
    pub(crate) fn odrun_taken_up(&mut self, who: Option<Named>) {
        if who == Some(Named::Odrun) && self.odrun.stage == Master::Buried {
            self.odrun.stage = Master::Down;
        }
    }

    // ---- in camp -----------------------------------------------------------

    /// After every action: she sits up in the morning.
    pub(crate) fn odrun_settle(&mut self, events: &mut Vec<Event>) {
        if self.odrun.stage == Master::Rite && self.day() >= self.odrun.until {
            self.odrun.stage = Master::Home;
            if self.at_camp() && self.death().is_none() {
                say(events, &text().home);
            }
        }
    }

    /// Takes the breath she was given off the looter's stamina, which is
    /// not written down with them.
    pub(crate) fn odrun_breath(&mut self) {
        let given = if self.odrun.breath { rules().breath } else { 0 };
        let p = self.player_mut();
        p.health.breath_given = given;
        p.stamina = p.stamina.min(p.stamina_max());
    }

    pub(crate) fn odrun_passes_on(&mut self) {
        self.odrun.breath = false;
    }

    pub fn odrun_position(&self) -> Option<GridPos> {
        if !self.at_camp() || self.odrun.stage != Master::Home {
            return None;
        }
        let taken = [
            self.fighter_position(),
            self.vergevil_position(),
            self.lighter_position(),
            self.chamberlain_position(),
        ];
        [-3, 3, -4, 4, 8, 9, 10, 11]
            .into_iter()
            .find_map(|dx| self.post_spot(&[dx]).filter(|p| !taken.contains(&Some(*p))))
    }

    pub(crate) fn odrun_speaker(&self) -> (String, String, Portrait) {
        (
            crate::text::text().term("master").into(),
            text().place.clone(),
            Portrait::Master,
        )
    }

    pub(crate) fn odrun_page(&self) -> Option<Dialogue> {
        if !self.within_talk(Who::Master) {
            return None;
        }
        let greeting = match (self.odrun.breath, self.heard_node("ma_met")) {
            (_, Some(_)) => "again",
            (true, None) => "first",
            (false, None) => "heir",
        };
        let (name, place, portrait) = self.odrun_speaker();
        let mut replies = self.talk_roots(Who::Master);
        replies.push(Reply {
            words: crate::leads::text().leave.clone(),
            check: None,
            next: Next::Leave,
        });
        Some(Dialogue {
            name,
            place,
            portrait,
            line: text().greetings[greeting].clone(),
            replies,
            detail: self.talk_refusals(Who::Master, None),
        })
    }

    // ---- the Leads page ----------------------------------------------------

    pub(crate) fn odrun_lead(&self) -> Option<Lead> {
        let (t, o) = (text(), &self.odrun);
        let mut clues = vec![t.steps.get(&o.stage)?.clone()];
        if let Some(p) = self.odrun_place() {
            clues.push(t.lies_in.replace("{field}", &self.field_named(p.slot)));
        }
        Some(Lead {
            title: t.title.clone(),
            heard: crate::leads::heard_from(&t.giver),
            clues,
            open: !matches!(o.stage, Master::Home | Master::Buried),
        })
    }

    pub(crate) fn odrun_pin(&self) -> Option<LeadPin> {
        let p = self.odrun_place().filter(|p| p.slot == self.here_slot())?;
        let (at, _) = self.mounds.get(p.mound as usize)?;
        Some(LeadPin {
            at: *at,
            text: text().pin.clone(),
        })
    }

    // ---- for the test scripts ----------------------------------------------

    /// "ready" gives the looter the Melee and the silver it takes, "ask",
    /// "hill" and "raise" do what the talk would, "varashi" stands the
    /// looter beside her and "morning" sleeps; "to" stands the
    /// looter near her under the hill, "fell" puts her down, "take" has
    /// her bones and sword in the pack, "home" has her in camp and "by"
    /// stands the looter beside her there.
    #[doc(hidden)]
    pub fn qa_odrun(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        let her = |w: &World| {
            w.actors()
                .find(|(_, a)| a.kind == ActorKind::HalfHand && a.alive)
                .map(|(id, a)| (id, a.pos))
        };
        match what {
            "ready" => {
                let melee = crate::Skill::Melee;
                self.player_mut().character.set_skill(melee, 3, i32::MAX);
                self.camp.banked += 100_000;
            }
            "varashi" => {
                let at = self.fighter_position()?;
                self.player_mut().pos = self.free_near(at, 1)?;
                self.refresh_sight();
            }
            "morning" => self.sleep(1, &mut events),
            "ask" => self.odrun_deed(Does::OdrunAsk, &mut events),
            "hill" => {
                self.odrun_deed(Does::OdrunHill, &mut events);
                self.odrun_place()?;
            }
            "to" => {
                let (id, at) = her(self)?;
                // Alone with her, or what shares the tomb gets there first.
                for (n, a) in self.actors.iter_mut().enumerate().skip(1) {
                    if n != id.0 as usize && a.pos.distance(at) < 20 {
                        a.alive = false;
                    }
                }
                self.player_mut().pos = self.free_near(at, 3)?;
                self.refresh_sight();
            }
            "fell" => {
                let id = her(self)?.0;
                self.hurt_creature(id, 99, &mut events);
                self.player_mut().health.wounds.clear();
                self.player_mut().health.dying = None;
            }
            "take" => {
                let body = self
                    .structures()
                    .find(|(id, s)| {
                        !s.gone
                            && self
                                .dead_in(*id)
                                .is_some_and(|d| d.who() == Some(Named::Odrun))
                    })
                    .map(|(id, s)| (id, s.pos))?;
                self.player_mut().pos = body.1;
                self.refresh_sight();
                self.gather_bones(body.0, &mut events);
                let sword = (0..self.items.len() as u32).map(ItemId).find(|id| {
                    self.is_odruns_sword(*id)
                        && matches!(self.item(*id).location, ItemLocation::Ground(_))
                })?;
                events.push(self.take(sword).0);
            }
            "raise" => self.odrun_deed(Does::OdrunRaise, &mut events),
            "home" => {
                self.odrun.stage = Master::Home;
                self.odrun.breath = true;
                self.odrun_breath();
            }
            "by" => {
                let at = self.odrun_position()?;
                self.player_mut().pos = self.free_near(at, 1)?;
                self.refresh_sight();
            }
            _ => return None,
        }
        Some(events)
    }

    /// How it stands with her, for the test scripts.
    pub fn odrun_line(&self) -> String {
        format!(
            "{:?} stamina {} bones {} sword {} hunting {}",
            self.odrun.stage,
            self.player().stamina_max(),
            self.carries_bones_of(Named::Odrun).is_some(),
            self.odruns_sword().is_some(),
            self.actors().any(|(_, a)| a.kind == ActorKind::HalfHand
                && a.alive
                && a.mind.state == crate::ai::State::Hunting),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::camp::{Rating, Trader};
    use crate::dialogue::Topic;
    use crate::rules::{Skill, MAX_RATING};
    use crate::talk::Key;
    use crate::trainer::Teacher;
    use crate::wound::Health;

    /// In camp, with the silver and the Melee it takes.
    fn camp(seed: u64) -> World {
        let b = Background::Warrior;
        let mut w = World::new_region_game(seed, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w.player_mut().pos = w.camp.gate.unwrap();
        w.qa_odrun("ready").unwrap();
        w.refresh_sight();
        w
    }

    fn at_trader(w: &mut World, trader: Trader) {
        let at = w.camp.gate.unwrap();
        let found = (-60..=60)
            .flat_map(|dy| (-60..=60).map(move |dx| at.offset(dx, dy)))
            .filter(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .collect::<Vec<_>>()
            .into_iter()
            .any(|p| {
                w.player_mut().pos = p;
                w.person_in_reach(trader)
            });
        assert!(found, "nobody can get to {trader:?}");
        w.refresh_sight();
    }

    fn say_to(w: &mut World, id: &str) -> Vec<Event> {
        let e = w.perform(Action::Say(Key::of(id)));
        assert!(!e.contains(&Event::Blocked), "{id}: {e:?}");
        e
    }

    fn asks(w: &World, who: Who) -> Vec<String> {
        w.talk_roots(who).into_iter().map(|r| r.words).collect()
    }

    /// Down in the field with her bones and sword in the pack, and back up.
    fn won(seed: u64) -> World {
        let mut w = camp(seed);
        for step in ["ask", "hill", "to", "fell", "take"] {
            w.qa_odrun(step)
                .unwrap_or_else(|| panic!("{step} in {seed}: {}", w.odrun_line()));
        }
        w.player_mut().pos = w.camp.gate.unwrap();
        w.refresh_sight();
        w
    }

    #[test]
    fn varashi_names_her_once_she_has_no_more_to_teach() {
        let mut w = camp(7);
        w.player_mut().pos = w.free_near(w.fighter_position().unwrap(), 1).unwrap();
        w.refresh_sight();
        let hers = |w: &World| {
            asks(w, Who::Fighter)
                .iter()
                .any(|a| a.contains("Who taught Vergevil?"))
        };
        w.player_mut().character.set_skill(Skill::Melee, 2, 99);
        assert!(!hers(&w));
        w.player_mut().character.set_skill(Skill::Melee, 3, 99);
        assert!(hers(&w));
        say_to(&mut w, "od_who");
        assert_eq!(w.master(), Master::Asked);
        assert!(!hers(&w), "once");
        assert!(w
            .leads()
            .iter()
            .any(|l| l.open && l.clues[0].contains("Odrun")));
        assert!(!w.leads_full());
        // Vergevil is not in camp, so it costs silver to find the hill.
        assert!(w.vergevil_position().is_none());
        at_trader(&mut w, Trader::Diggers);
        let had = w.funds();
        say_to(&mut w, "dig_od");
        assert_eq!(had - w.funds(), rules().hill * 10);
        assert_eq!(w.master(), Master::Marked);
        assert!(w.lead_pins().contains(&w.odrun_pin().unwrap()));
    }

    #[test]
    fn she_has_a_hill_of_her_own_in_every_field() {
        for seed in [3, 7, 11] {
            let mut w = camp(seed);
            for job in ["Glove", "Water", "Hallams"] {
                w.qa_jobs(&format!("hill {job}")).unwrap();
            }
            w.qa_odrun("ask").unwrap();
            w.qa_odrun("hill").unwrap();
            let mut mounds = w.sought_mounds();
            assert_eq!(mounds.len(), 4);
            mounds.sort_unstable();
            mounds.dedup();
            assert_eq!(mounds.len(), 4, "in {seed}");
            let (_, her) = w
                .actors()
                .find(|(_, a)| a.kind == ActorKind::HalfHand)
                .unwrap();
            assert!(w.is_passable(her.pos));
        }
    }

    #[test]
    fn she_leaves_her_bones_and_a_sword_nobody_buys() {
        let w = won(7);
        assert_eq!(w.master(), Master::Down);
        let bones = w.carries_bones_of(Named::Odrun).unwrap();
        let sword = w.odruns_sword().unwrap();
        for id in [bones, sword] {
            assert!(w.bid(Trader::Fence, id).is_none());
            assert!(w.bid_refusal(Trader::Smith, id).is_some());
        }
        assert_eq!(w.item(sword).display_name(), text().sword.name);
        assert!(w.odrun_pin().is_none());
    }

    #[test]
    fn she_is_raised_for_silver_and_a_breath_and_teaches_to_the_top() {
        let mut w = won(7);
        at_trader(&mut w, Trader::Witch);
        let (pool, had) = (w.player().stamina_max(), w.funds());
        say_to(&mut w, "nan_od_raise");
        assert_eq!(had - w.funds(), rules().raise * 10);
        assert_eq!(w.player().stamina_max(), pool - 1);
        assert!(w.odruns_sword().is_none() && w.carries_bones_of(Named::Odrun).is_none());
        assert!(w.odrun_position().is_none(), "not before morning");
        let mut events = Vec::new();
        w.sleep(1, &mut events);
        w.perform(Action::Wait);
        assert_eq!(w.master(), Master::Home);
        assert_eq!(w.player().stamina_max(), pool - 1, "for good");
        w.qa_odrun("by").unwrap();
        let page = w.dialogue(&Topic::Below(Who::Master)).unwrap();
        assert_eq!(page.line, text().greetings["first"]);
        say_to(&mut w, "ma_met");
        let page = w.dialogue(&Topic::Below(Who::Master)).unwrap();
        assert_eq!(page.line, text().greetings["again"]);
        let (her, melee) = (Teacher::People(Who::Master), Rating::Skill(Skill::Melee));
        while w.rating(melee) < MAX_RATING {
            let was = w.rating(melee);
            w.camp.raised_skill = false;
            w.perform(Action::Learn(her, melee));
            assert_eq!(w.rating(melee), was + 1);
        }
    }

    #[test]
    fn the_breath_is_there_after_a_save_and_not_in_the_next_looter() {
        let mut w = camp(7);
        let pool = w.player().stamina_max();
        w.qa_odrun("home").unwrap();
        let dir = std::env::temp_dir().join(format!("odrun_{}", std::process::id()));
        crate::save::save(&dir, &w).unwrap();
        let back = crate::save::load(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(back.player().stamina_max(), pool - 1);
        assert_eq!(back, w);
        // A new body has all of its breath.
        w.player_mut().health = Health::default();
        w.leads_pass_on();
        assert_eq!(w.player().stamina_max(), pool);
        assert_eq!(w.master(), Master::Home);
        w.qa_odrun("by").unwrap();
        let page = w.dialogue(&Topic::Below(Who::Master)).unwrap();
        assert_eq!(page.line, text().greetings["heir"]);
        assert!(!asks(&w, Who::Master).iter().any(|a| a.contains("breath")));
    }

    #[test]
    fn she_can_be_buried_and_taken_up_again() {
        let mut w = won(7);
        let grave = w
            .structures()
            .find(|(_, s)| {
                matches!(
                    s.kind,
                    StructureKind::Sarcophagus | StructureKind::Coffin | StructureKind::Niche
                ) && !s.hidden
                    && !s.gone
                    && w.free_near(s.pos, 1)
                        .is_some_and(|p| p.distance(s.pos) == 1)
            })
            .map(|(id, s)| (id, s.pos))
            .unwrap();
        w.open_grave_for_test(grave.0);
        w.player_mut().pos = w.free_near(grave.1, 1).unwrap();
        w.refresh_sight();
        if w.dead_in(grave.0).is_some() {
            w.gather_bones(grave.0, &mut Vec::new());
        }
        let mood = w.mood();
        let bones = w.carries_bones_of(Named::Odrun).unwrap();
        let mut events = Vec::new();
        w.lay_bones(bones, &mut events);
        assert_eq!(w.master(), Master::Buried, "{events:?}");
        assert!(w.mood() > mood);
        assert!(w.leads().iter().all(|l| !l.open));
        w.gather_bones(grave.0, &mut events);
        assert_eq!(w.master(), Master::Down);
    }
}
