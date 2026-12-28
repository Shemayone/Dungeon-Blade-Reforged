//! What a looter leaves behind. The one who dies is gone; their body
//! and everything on it stay where they fell, in the field they fell
//! in, and the next looter wakes in the same camp. A body left alone
//! may be stripped by the other gangs or get up again in its own gear.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{Actor, ActorId, ActorKind};
use crate::background::Background;
use crate::container::ContainerId;
use crate::entity::{EquipSlot, ItemId, ItemLocation, StructureId, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::rules::Character;
use crate::world::{Event, World};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyRules {
    pub rest_passes: u8,
    pub rise: u32,
    pub strip: u32,
    pub marked: u8,
    pub ring_bonus: i32,
    pub act_bonus: i32,
    pub most_bonus: i32,
    pub hall_bonus: i32,
    pub lay_turns: u32,
    pub lay_dread: i32,
}

impl LegacyRules {
    pub fn parse(source: &str) -> Result<LegacyRules, String> {
        let data: LegacyRules = ron::from_str(source).map_err(|e| {
            format!(
                "data/legacy.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if data.rise + data.strip > 100 {
            return Err("data/legacy.ron: rise and strip are shares of a hundred".into());
        }
        Ok(data)
    }
}

static RULES: OnceLock<LegacyRules> = OnceLock::new();

/// The numbers, read once: from the file beside the source in a debug
/// build, and from the copy built in otherwise.
pub fn rules() -> &'static LegacyRules {
    RULES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/legacy.ron");
        let built_in = include_str!("../../../data/legacy.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(source) => LegacyRules::parse(&source),
                Err(e) => Err(format!("data/legacy.ron: {e}")),
            }
        } else {
            LegacyRules::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// A looter of this camp who gave the barrows up and stayed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retired {
    pub name: String,
    pub background: Option<Background>,
    /// The day they hung the pack up.
    pub day: u32,
    /// The visit on which they last told what they know.
    pub told: u32,
}

/// How a looter who fell lies now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rest {
    /// Where they fell, with all they had.
    Lying,
    /// Gone through by the other gangs.
    Stripped,
    /// Up and walking, in their own gear.
    Risen,
    /// Put down a second time. They do not get up again.
    Stilled,
    /// Laid out under stones by one who came after.
    Buried,
    /// Went down in a forgiving world and woke in camp: what they
    /// carried lies here, and the body never gets up.
    Spared,
}

/// A looter of this camp who died in this field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fallen {
    pub name: String,
    pub background: Option<Background>,
    pub cause: String,
    /// The day they died, counted from 1.
    pub day: u32,
    pub pos: GridPos,
    /// The body, or the stones over it.
    pub body: StructureId,
    /// What they carried, as it lies with the body.
    pub pack: Option<ContainerId>,
    /// What they had in their hand.
    pub wielded: Option<ItemId>,
    /// Sorcerer's marks they died with.
    pub marks: u8,
    pub rest: Rest,
    /// Restock passes they have lain through.
    pub passes: u8,
    /// The thing that walks, while they are risen.
    pub risen: Option<ActorId>,
}

/// The dead of one field. It stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Legacy {
    pub fallen: Vec<Fallen>,
}

/// A reading of the final action and the existing save. Rendering it must
/// never advance the clock, place a body or decide the fate of the gear.
#[derive(Debug, PartialEq, Eq)]
pub struct Aftermath {
    pub title: String,
    pub cause: String,
    pub when: String,
    pub moment: String,
    pub site: String,
    pub left: &'static str,
    pub gear: Vec<String>,
    pub remains: String,
    pub choice: &'static str,
    pub go_on: &'static str,
}

fn say(events: &mut Vec<Event>, line: impl Into<String>) {
    events.push(Event::Message(line.into()));
}

impl World {
    pub fn legacy(&self) -> &Legacy {
        &self.legacy
    }

    /// Only cite a roll or blow recorded before this death. An action can
    /// also end in illness, bleeding or an accident without a combat roll.
    fn last_moment(&self, events: &[Event]) -> String {
        use crate::fight::Impact;
        let t = &crate::hints::words().death;
        let end = events
            .iter()
            .position(|e| matches!(e, Event::Died(_)))
            .unwrap_or(0);
        for (i, event) in events[..end].iter().enumerate().rev() {
            match event {
                Event::Strike(s) if s.defender.id == ActorId::PLAYER => match s.impact {
                    Impact::Fell => {
                        // record_attack places the roll immediately before the
                        // strike, while unlogged strikes carry no such roll.
                        if let Some(Event::Attack(roll)) = events[..i].last() {
                            return t
                                .last_hit
                                .replace("{total}", &roll.total.to_string())
                                .replace("{defence}", &roll.defence.to_string());
                        }
                        return t.finished.clone();
                    }
                    Impact::Wound(place, severity) => {
                        return t
                            .struck
                            .replace("{severity}", severity.name())
                            .replace("{part}", place.name());
                    }
                    _ => {}
                },
                Event::Check(roll) if !roll.success => {
                    let name = roll.school.map_or_else(|| roll.skill.name(), |s| s.name());
                    return t
                        .failed
                        .replace("{skill}", name)
                        .replace("{total}", &roll.total.to_string())
                        .replace("{target}", &roll.target.to_string());
                }
                _ => {}
            }
        }
        let p = self.player();
        if p.health.is_bleeding() {
            return t.bleeding.clone();
        }
        t.condition
            .replace("{stamina}", &p.stamina.to_string())
            .replace("{dread}", &p.dread.to_string())
    }

    /// Name the place whose local map will hold the mark. On the country
    /// map the diggers leave the pack at the gate. There is no local camp map.
    fn recovery_site(&self) -> String {
        let t = &crate::hints::words().death;
        if self.abroad().is_some() {
            return t.gate.clone();
        }
        if self.at_camp() {
            return t.camp.clone();
        }
        let at = self.player().pos;
        let mut place = if self.in_the_wild().is_some() {
            t.wild.clone()
        } else {
            self.region()
                .and_then(|r| r.slots.get(r.here))
                .map_or_else(|| t.field.clone(), |slot| slot.name.clone())
        };
        if at.level != 0 {
            place = t
                .level
                .replace("{place}", &place)
                .replace("{level}", &at.level.to_string());
            if self.is_crypt_level(at.level) {
                if let Some(mound) = self.mound_over(at) {
                    place = t
                        .mound
                        .replace("{place}", &place)
                        .replace("{mound}", &mound);
                }
            }
        }
        place
    }

    pub fn aftermath(&self, events: &[Event]) -> Option<Aftermath> {
        let death = self.death()?;
        let t = &crate::hints::words().death;
        let (title, left, remains, go_on) = if self.forgiving() {
            (
                &t.spared_title,
                &t.spared_left,
                t.spared.clone(),
                &t.spared_go_on,
            )
        } else {
            (
                &t.title,
                &t.left,
                t.inherits
                    .replace("{points}", &self.heir_points().to_string()),
                &t.go_on,
            )
        };
        let mut gear: Vec<_> = self
            .carried_items()
            .into_iter()
            .map(|i| self.item(i).display_name())
            .collect();
        gear.sort();
        gear.dedup();
        let choice = if gear.is_empty() {
            &t.empty
        } else if self.at_camp() || self.abroad().is_some() {
            &t.recover_camp
        } else {
            &t.recover
        };
        Some(Aftermath {
            title: title.replace("{name}", &self.player().name),
            cause: death.cause.clone(),
            when: crate::road::clock(death.turn),
            moment: self.last_moment(events),
            site: self.recovery_site(),
            left,
            gear,
            remains: remains.replace("{silver}", &crate::camp::silver(self.camp.banked)),
            choice,
            go_on,
        })
    }

    /// The points a looter who comes after has to spend: the usual, and
    /// some for each ring beyond the nearest that this camp has walked,
    /// and for the king's hall.
    pub fn heir_points(&self) -> i32 {
        let rings = self.region().map_or(0, |r| {
            r.slots
                .iter()
                .filter(|s| s.visited)
                .map(|s| s.ring as i32)
                .max()
                .unwrap_or(0)
        });
        let acts = self.story_act() as i32 - 1;
        let bonus = (rules().ring_bonus * rings)
            .max(rules().act_bonus * acts)
            .min(rules().most_bonus);
        let hall = if self.holds_the_hall() {
            rules().hall_bonus
        } else {
            0
        };
        crate::rules::CREATION_POINTS + bonus + hall
    }

    /// The fallen looter a body or a heap of stones is, if it is one.
    pub fn fallen_at(&self, body: StructureId) -> Option<&Fallen> {
        self.legacy.fallen.iter().find(|f| f.body == body)
    }

    /// The fallen looter a walking thing was, if it was one.
    pub fn fallen_risen(&self, actor: ActorId) -> Option<&Fallen> {
        self.legacy
            .fallen
            .iter()
            .find(|f| f.rest == Rest::Risen && f.risen == Some(actor))
    }

    /// Puts an item with a body if there is room, and beside it if not.
    fn leave_with(&mut self, item: ItemId, pack: Option<ContainerId>, at: GridPos) {
        self.detach(item);
        let (w, h) = self.item_size(item);
        let fits = pack.is_some_and(|c| {
            self.containers[c.0 as usize]
                .place_first_fit(item, w, h)
                .is_some()
        });
        match (fits, pack) {
            (true, Some(c)) => self.items[item.0 as usize].location = ItemLocation::Container(c),
            _ => self.reattach(item, ItemLocation::Ground(at), None),
        }
    }

    /// Everything the looter has on them goes into `pack`, and what
    /// does not fit there onto the ground at `spot`.
    fn unload_looter(&mut self, pack: Option<ContainerId>, spot: GridPos) {
        // What was worn and held first, then what the bag and the belt
        // held, then the bag.
        let worn: Vec<ItemId> = self.player().equipment.iter().flatten().copied().collect();
        let bags: Vec<ItemId> = worn
            .iter()
            .copied()
            .filter(|i| self.item(*i).container.is_some())
            .collect();
        for item in worn.iter().copied().filter(|i| !bags.contains(i)) {
            self.leave_with(item, pack, spot);
        }
        for storage in self.carried_storages() {
            let inside: Vec<ItemId> = self
                .container(storage)
                .items()
                .into_iter()
                .map(|(i, _, _)| i)
                .collect();
            for item in inside {
                self.leave_with(item, pack, spot);
            }
        }
        for bag in bags {
            self.leave_with(bag, pack, spot);
        }
        for slot in self.player_mut().equipment.iter_mut() {
            *slot = None;
        }
    }

    /// The dead looter becomes a body on the floor with what they had.
    fn lay_body(&mut self) -> usize {
        // One who died out in the country is carried to the camp's gate.
        self.leave_country();
        let at = self.player().pos;
        // On the cell itself if nothing stands there, else beside it.
        let bare = |w: &World, p: GridPos| {
            w.is_passable(p)
                && w.levels[p.level]
                    .cell(p.x, p.y)
                    .is_some_and(|c| c.structures.is_empty())
        };
        let spot = std::iter::once(at)
            .chain(
                Dir8::ALL
                    .into_iter()
                    .map(|d| at.offset(d.delta().0, d.delta().1)),
            )
            .find(|p| bare(self, *p))
            .unwrap_or(at);
        let body = self.spawn_structure(StructureKind::DeadLooter, spot);
        let pack = self.structure(body).container;

        let wielded = self.player().equipment[EquipSlot::MainHand.index()];
        self.unload_looter(pack, spot);

        let day = (self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)) as u32 + 1;
        let cause = self
            .over
            .as_ref()
            .map_or_else(String::new, |o| o.cause.clone());
        self.legacy.fallen.push(Fallen {
            name: self.player().name.clone(),
            background: self.background,
            cause,
            day,
            pos: spot,
            body,
            pack,
            wielded,
            marks: self.sorcery.marks,
            rest: Rest::Lying,
            passes: 0,
            risen: None,
        });
        self.legacy.fallen.len() - 1
    }

    /// The looter is dead, and another takes their place in the same
    /// camp: the body stays where it fell with everything on it, and
    /// the field, the camp chest, the bank and what the camp knows stay
    /// as they are. Does nothing while the looter lives.
    pub fn next_looter(
        &mut self,
        name: &str,
        character: Character,
        background: Option<Background>,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        if self.over.is_none() {
            return events;
        }
        let n = self.lay_body();
        let (dead, at) = (
            self.legacy.fallen[n].name.clone(),
            self.legacy.fallen[n].pos,
        );
        self.story.lost_looters.push(dead.clone());

        self.hands_scatter();

        self.take_the_tent(name, character, background);

        self.settlement.memorial_visit = Some(self.camp.visit);
        // The camp knows where the last one went down.
        let whereabouts = match self.mound_over(at) {
            Some(mound) => format!("under {mound}"),
            None if at.level == 0 => "out among the mounds".to_string(),
            None => "under the barrows".to_string(),
        };
        self.marks.push(crate::travel::Mark {
            pos: at,
            chalk: false,
            text: format!("{dead} fell here"),
        });
        say(
            &mut events,
            format!(
                "The camp is still talking of {dead}, who went down {whereabouts} and did not come up. Someone has marked the place on your map. What {dead} carried is there yet, unless the dead or the other gangs have it."
            ),
        );
        self.camp_stirs(&mut events);
        self.refresh_sight();
        events
    }

    /// Another looter wakes in the camp's tent in place of the one who
    /// had it: new ratings and a new kit, the same camp. The field has
    /// until the next dawn to itself.
    /// Hired hands who were along make their own way and do not hire on
    /// again; what they carried for the looter lies where they stood.
    fn hands_scatter(&mut self) {
        let mut out = Vec::new();
        for h in 0..self.hire.hands.len() {
            let Some(actor) = self.hire.hands[h].actor else {
                continue;
            };
            out.push(h);
            let stood = self.actor(actor).pos;
            if let Some(pack) = self.hire.hands[h].pack {
                for (item, _, _) in self.container(pack).items() {
                    self.detach(item);
                    self.reattach(item, ItemLocation::Ground(stood), None);
                }
            }
            self.actors[actor.0 as usize].alive = false;
            self.hire.hands[h].actor = None;
            self.hire.hands[h].lot = crate::hire::Lot::Gone;
        }
        self.couple_scatters(&out);
        self.blade_scatters(&out);
        self.hire.owed = 0;
        self.goods = Default::default();
        self.loot_shares.clear();
        self.silver.partners.clear();
        self.hire.sharing.clear();
    }

    /// Whether this world forgives a looter who goes down.
    pub fn forgiving(&self) -> bool {
        self.forgiving
    }

    /// Makes this world a forgiving one, or not. Only as it starts.
    pub fn set_forgiving(&mut self, on: bool) {
        self.forgiving = on;
    }

    /// In a forgiving world, the looter who went down wakes in their tent
    /// at the next dawn, with one serious wound dressed and nothing of
    /// what they carried, which lies where they fell with a body that
    /// never gets up. Skills, rites and marks are kept (decision 9.5).
    /// Does nothing in a world that does not forgive, or for the living.
    pub fn wake_spared(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        if self.over.is_none() || !self.forgiving {
            return events;
        }
        let n = self.lay_body();
        self.legacy.fallen[n].rest = Rest::Spared;
        let (name, at) = (
            self.legacy.fallen[n].name.clone(),
            self.legacy.fallen[n].pos,
        );
        self.hands_scatter();
        let bed = self.camp_bed.unwrap_or(self.player().pos);
        let scars = self.player().health.scars;
        let p = self.player_mut();
        p.alive = true;
        p.pos = bed;
        p.dread = 0;
        p.grabbing = false;
        p.guarding = false;
        p.fumbled = false;
        p.health = crate::wound::Health {
            wounds: vec![crate::wound::Wound {
                location: crate::wound::Location::Body,
                severity: crate::wound::Severity::Serious,
                treated: true,
            }],
            scars,
            ..Default::default()
        };
        p.stamina = p.stamina_max();
        self.recovery.clear();
        self.start_recovery();
        self.end_pact_in_camp(&mut events);
        self.over = None;
        self.fight_on = false;
        self.end_guided_trip();
        self.task = None;
        self.pending = None;
        self.kept.0.clear();
        self.pause_voice();
        self.haunt = None;
        self.panic_left = 0;
        self.light_failed = false;
        let turns = (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)
            - crate::light::turn_of_day(self.turn());
        self.skip(turns, &mut Vec::new());
        self.player_mut().next_time = self.time;
        self.marks.push(crate::travel::Mark {
            pos: at,
            chalk: false,
            text: format!("{name} went down here"),
        });
        say(
            &mut events,
            format!(
                "{name} wakes in the tent at dawn, stiff and dressed in someone else's bandages, with nothing but the shirt they lie in. The diggers carried them back. What they had lies where they went down; the place is marked on the map."
            ),
        );
        self.refresh_sight();
        events
    }

    /// The trip ends with the looter. An offer still waiting at camp
    /// survives if the looter fell before the guide could reach them.
    fn end_guided_trip(&mut self) {
        if matches!(self.guests.tutorial, crate::tutorial::Tutorial::Paid { .. }) {
            self.guests.tutorial = crate::tutorial::Tutorial::Off;
        }
    }

    pub(crate) fn take_the_tent(
        &mut self,
        name: &str,
        character: Character,
        background: Option<Background>,
    ) {
        self.remember_the_look();
        // The new looter, in the bed the last one left.
        let bed = self.camp_bed.unwrap_or(self.player().pos);
        let mut looter = Actor::new(ActorKind::Looter, bed, self.time);
        looter.next_time = self.time;
        self.actors[0] = looter;
        self.recovery.clear();
        self.over = None;
        self.fight_on = false;
        self.task = None;
        self.pending = None;
        self.kept.0.clear();
        self.haunt = None;
        self.leads_pass_on();
        self.beasts_pass_on();
        self.potions_pass_on();
        self.next_listener();
        let wards = std::mem::take(&mut self.sorcery.wards);
        self.outfit(name, character, background);
        self.sorcery.wards = wards;
        // The next looter owes nothing the last one borrowed; the witch
        // still counts her lesson for the visit.
        self.later = crate::later::Later {
            lesson_visit: self.later.lesson_visit,
            ..Default::default()
        };
        self.lore.cursed.clear();
        self.lore.judged.clear();
        self.lore.blind_until = 0;
        self.lore.weak_until = 0;
        self.lore.weak_pool = 0;
        self.lore.blessed = false;
        self.training = Default::default();
        self.camp.debt = 0;
        self.camp.lessons.clear();
        self.camp.legend = false;
        self.camp.visit += 1;
        self.dealings.street.clear();
        self.goods = Default::default();
        self.loot_shares.clear();
        self.silver = Default::default();
        self.end_guided_trip();
        self.meetings = Default::default();
        self.melee.seen.clear();
        self.refresh_mood();
        // The camp table should not reward a successor for the dead
        // looter's hunger or thirst.
        self.larder = Default::default();
        self.hire.sharing.clear();
        self.settlement.seated = false;
        self.camp.haggled.clear();
        self.camp.sold.clear();
        self.camp.bought.clear();
        self.camp.told = 0;
        self.camp.raised_skill = false;
        self.camp.raised_attribute = false;
        let silver = background.unwrap_or(Background::Thief).silver();
        self.earn(silver * 10, &mut Vec::new());

        // They come in with the next dawn, and the field has had that
        // long to itself.
        let turns = (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)
            - crate::light::turn_of_day(self.turn());
        self.skip(turns, &mut Vec::new());
        self.restock(&mut Vec::new());
    }

    /// Why the looter cannot give the barrows up just now, if they
    /// cannot.
    pub fn cannot_retire(&self) -> Option<String> {
        if self.over.is_some() {
            return Some("It is late for that.".into());
        }
        if !self.at_camp() {
            return Some("That is done in camp, not out here.".into());
        }
        if let Some(reason) = self.silver_block().or_else(|| self.goods_block()) {
            return Some(reason);
        }
        if !self.hands_out().is_empty() || self.hire.owed > 0 {
            return Some("Pay off your hired hands first.".into());
        }
        if self.camp.debt > 0 {
            return Some("The keeper wants what she is owed first.".into());
        }
        None
    }

    /// The living looter gives the barrows up and stays in camp, where
    /// they sit with the old diggers and tell what they know; another
    /// takes the tent. What they carried goes into the tent's chest,
    /// and what will not fit lies beside the bed. Does nothing where
    /// [`World::cannot_retire`] says no.
    pub fn retire(
        &mut self,
        name: &str,
        character: Character,
        background: Option<Background>,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        if self.cannot_retire().is_some() {
            return events;
        }
        let old = self.player().name.clone();
        let bed = self.camp_bed.unwrap_or(self.player().pos);
        let chest = self
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Chest && Some(s.pos.level) == self.camp.level)
            .and_then(|(_, s)| s.container);
        self.unload_looter(chest, bed);
        let day = self.day();
        self.camp.retired.push(Retired {
            name: old.clone(),
            background: self.background,
            day,
            told: 0,
        });
        self.take_the_tent(name, character, background);
        let lines = &crate::text::text().camp.old_hand.leaving;
        let line = lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize]
            .replace("{name}", &old)
            .replace("{next}", name);
        say(&mut events, line);
        say(
            &mut events,
            format!(
                "What {old} carried is in the tent, in the chest and beside the bed. {old} will tell what they know of the field to whoever asks at the rumour table."
            ),
        );
        self.camp_stirs(&mut events);
        self.refresh_sight();
        events
    }

    /// Seat the newest witnesses first. The diggers still list every name.
    pub(crate) fn seat_old_hands(&mut self) {
        let Some(level) = self.camp.level else {
            return;
        };
        let Some(table) = self
            .structures()
            .find(|(_, s)| {
                s.kind == StructureKind::CampFolk(crate::camp::Trader::Diggers)
                    && s.pos.level == level
            })
            .map(|(_, s)| s.pos)
        else {
            return;
        };
        let n_retired = self.camp.retired.len().min(u8::MAX as usize);
        // A long campaign can outgrow the three places on the bench.
        // Reuse the oldest stool, keeping its structure ID and position.
        for st in &mut self.structures {
            if let StructureKind::OldHand(n) = st.kind {
                if st.pos.level == level && !st.gone && n_retired > n as usize + 3 {
                    let n = n as usize;
                    st.kind = StructureKind::OldHand((n + 3 * ((n_retired - 1 - n) / 3)) as u8);
                }
            }
        }
        for n in (n_retired.saturating_sub(3)..n_retired).rev() {
            let kind = StructureKind::OldHand(n as u8);
            if self
                .structures()
                .any(|(_, s)| s.kind == kind && s.pos.level == level && !s.gone)
            {
                continue;
            }
            let bare = |w: &World, p: GridPos| {
                w.is_passable(p)
                    && p != w.player().pos
                    && Some(p) != w.camp_bed
                    && w.levels[p.level]
                        .cell(p.x, p.y)
                        .is_some_and(|c| c.structures.is_empty())
            };
            // Reserve the short bench only. Everyone can still be
            // reached through the diggers' list once the bench is full.
            let spot = [-1, -2, -3]
                .into_iter()
                .map(|dx| table.offset(dx, 1))
                .find(|p| bare(self, *p));
            if let Some(spot) = spot {
                self.spawn_structure(kind, spot);
            }
        }
    }

    /// A word with one who gave the barrows up: a greeting, and the
    /// old diggers' table opens.
    pub(crate) fn talk_old_hand(&mut self, n: usize, events: &mut Vec<Event>) -> u32 {
        let Some(name) = self.camp.retired.get(n).map(|r| r.name.clone()) else {
            return cost::FREE;
        };
        let lines = &crate::text::text().camp.old_hand.greetings;
        let line = &lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize];
        say(events, format!("{name}: \"{line}\""));
        events.push(Event::Trade(crate::camp::Trader::Diggers));
        self.welcome(
            crate::conversations::Speaker::Retired(n as u8),
            line.clone(),
            events,
        );
        cost::FREE
    }

    /// The name of one who stands in camp retired, for whoever looks.
    pub fn old_hand(&self, n: u8) -> Option<&Retired> {
        self.camp.retired.get(n as usize)
    }

    /// The name of the mound a place lies under or on, if the camp has
    /// one for it.
    fn mound_over(&self, at: GridPos) -> Option<String> {
        let zone = self.zone_at(at);
        if zone == 0 {
            return None;
        }
        (0..self.mounds.len())
            .find(|m| self.zone_at(self.mounds[*m].0) == zone)
            .map(|m| self.mound_place(m))
    }

    /// What a restock pass does to the fallen of this field. Returns
    /// how many of them got up.
    pub(crate) fn fallen_restock(&mut self, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let mut up = 0;
        for n in 0..self.legacy.fallen.len() {
            if self.legacy.fallen[n].rest == Rest::Spared {
                // Nothing rises from it; a gang may still go through it.
                self.legacy.fallen[n].passes = self.legacy.fallen[n].passes.saturating_add(1);
                if self.legacy.fallen[n].passes >= d.rest_passes
                    && self.play_rng.range(1, 100) as u32 <= d.strip
                {
                    self.strip_fallen(n);
                    let name = self.legacy.fallen[n].name.clone();
                    say(
                        events,
                        format!("Word at the fire: one of the gangs found where {name} went down, and went through what was left there."),
                    );
                }
                continue;
            }
            if self.legacy.fallen[n].rest != Rest::Lying {
                continue;
            }
            self.legacy.fallen[n].passes = self.legacy.fallen[n].passes.saturating_add(1);
            if self.legacy.fallen[n].passes < d.rest_passes {
                continue;
            }
            let at = self.legacy.fallen[n].pos;
            let marked = self.legacy.fallen[n].marks >= d.marked;
            // Nothing gets up under the sky or among the tents.
            let under = at.level != 0 && Some(at.level) != self.camp.level;
            let roll = self.play_rng.range(1, 100) as u32;
            if under && (marked || roll <= d.rise) {
                if self.raise_fallen(n) {
                    up += 1;
                }
            } else if roll > d.rise && roll <= d.rise + d.strip {
                self.strip_fallen(n);
                let name = self.legacy.fallen[n].name.clone();
                say(
                    events,
                    format!("Word at the fire: one of the gangs found {name} and went through the pack."),
                );
            }
        }
        up
    }

    /// The body gets up, in what it wore and with what it carried.
    pub(crate) fn raise_fallen(&mut self, n: usize) -> bool {
        let f = &self.legacy.fallen[n];
        let (at, body, marked) = (f.pos, f.body, f.marks >= rules().marked);
        let kind = if marked {
            ActorKind::Wight
        } else {
            ActorKind::RisenLooter
        };
        let spot = std::iter::once(at)
            .chain(
                Dir8::ALL
                    .into_iter()
                    .map(|d| at.offset(d.delta().0, d.delta().1)),
            )
            .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none());
        let Some(id) = spot.and_then(|p| self.spawn_actor(kind, p)) else {
            return false;
        };
        self.actors[id.0 as usize].name = self.legacy.fallen[n].name.clone();
        // The pack goes with the one who wears it.
        let st = &mut self.structures[body.0 as usize];
        st.gone = true;
        st.container = None;
        if let Some(cell) = self.levels[at.level].cell_mut(at.x, at.y) {
            cell.structures.retain(|s| *s != body);
        }
        let f = &mut self.legacy.fallen[n];
        f.rest = Rest::Risen;
        f.risen = Some(id);
        true
    }

    /// The other gangs take what the body had.
    pub(crate) fn strip_fallen(&mut self, n: usize) {
        if let Some(pack) = self.legacy.fallen[n].pack {
            for (item, _, _) in self.container(pack).items() {
                if self.blade_is_taken(item) {
                    self.detach(item);
                    self.items[item.0 as usize].location = ItemLocation::Gone;
                }
            }
        }
        let f = &mut self.legacy.fallen[n];
        f.rest = Rest::Stripped;
        f.wielded = None;
    }

    /// A risen looter is put down: the body lies again, where it fell
    /// this time, with the pack still on it. True if the thing that
    /// fell was one.
    pub(crate) fn risen_falls(
        &mut self,
        actor: ActorId,
        at: GridPos,
        events: &mut Vec<Event>,
    ) -> bool {
        let Some(n) = self
            .legacy
            .fallen
            .iter()
            .position(|f| f.rest == Rest::Risen && f.risen == Some(actor))
        else {
            return false;
        };
        let body = self.spawn_structure(StructureKind::DeadLooter, at);
        if let Some(pack) = self.legacy.fallen[n].pack {
            self.structures[body.0 as usize].container = Some(pack);
        }
        let f = &mut self.legacy.fallen[n];
        f.rest = Rest::Stilled;
        f.risen = None;
        f.body = body;
        f.pos = at;
        let name = f.name.clone();
        if let Some(mark) = self
            .marks
            .iter_mut()
            .find(|m| !m.chalk && m.text == format!("{name} fell here"))
        {
            mark.pos = at;
        }
        say(
            events,
            format!(
                "It is {name} again, and only {name}, and lies still. The pack is on the body yet."
            ),
        );
        true
    }

    /// What the looter sees when a risen looter is first met.
    pub(crate) fn risen_sight(&self, actor: ActorId) -> Option<String> {
        let f = self.fallen_risen(actor)?;
        let held = f
            .wielded
            .filter(|i| self.item(*i).location != ItemLocation::Gone)
            .map(|i| self.item(i).display_name());
        Some(match held {
            Some(held) => format!(
                "You know the coat, and then the face. It is {}, who died down here, and the {held} is still in the hand.",
                f.name
            ),
            None => format!(
                "You know the coat, and then the face. It is {}, who died down here.",
                f.name
            ),
        })
    }

    /// Whether the body of a looter of this camp can be laid out.
    pub fn can_lay_out(&self, body: StructureId) -> bool {
        self.over.is_none()
            && !self.fight_on
            && self
                .fallen_at(body)
                .is_some_and(|f| matches!(f.rest, Rest::Lying | Rest::Stripped | Rest::Stilled))
    }

    /// Straightens the body and heaps stones over it. What it carried
    /// is set beside it; it will not get up, and the looter's own
    /// dread is a little less.
    pub(crate) fn lay_out(&mut self, body: StructureId, events: &mut Vec<Event>) -> u32 {
        if !self.can_lay_out(body) || !self.player().pos.is_adjacent(self.structure(body).pos) {
            say(events, "There is nobody here to lay out.");
            return cost::FREE;
        }
        let d = rules();
        let n = self
            .legacy
            .fallen
            .iter()
            .position(|f| f.body == body)
            .expect("checked");
        let at = self.structure(body).pos;
        if let Some(pack) = self.legacy.fallen[n].pack {
            for (item, _, _) in self.container(pack).items() {
                self.detach(item);
                self.reattach(item, ItemLocation::Ground(at), None);
            }
        }
        let st = &mut self.structures[body.0 as usize];
        st.kind = StructureKind::Grave;
        st.container = None;
        let f = &mut self.legacy.fallen[n];
        f.rest = Rest::Buried;
        f.pack = None;
        let name = f.name.clone();
        say(
            events,
            format!(
                "You straighten {name}'s limbs, set what they carried to one side and heap stones over them, with the flattest one upright at the head. It takes a while. {name} will lie quiet now."
            ),
        );
        let eased = self.player().dread.min(d.lay_dread);
        if eased > 0 {
            self.player_mut().dread -= eased;
            say(events, "Something in you is quieter for it too.");
        }
        cost::STEP * d.lay_turns
    }

    /// For the scripted run: the looter drops dead where they stand.
    pub fn qa_die(&mut self, cause: &str) -> Vec<Event> {
        let mut events = Vec::new();
        self.die(cause.to_string(), &mut events);
        events
    }

    /// For the scripted run: the first of the fallen gets up.
    pub fn qa_raise_fallen(&mut self) -> bool {
        match self
            .legacy
            .fallen
            .iter()
            .position(|f| f.rest == Rest::Lying)
        {
            Some(n) => self.raise_fallen(n),
            None => false,
        }
    }

    /// How the fallen of this field lie: for the test scripts.
    pub fn legacy_line(&self) -> String {
        let all: Vec<String> = self
            .legacy
            .fallen
            .iter()
            .map(|f| {
                format!(
                    "{} {:?} at {},{},{} passes {}",
                    f.name, f.rest, f.pos.level, f.pos.x, f.pos.y, f.passes
                )
            })
            .collect();
        format!(
            "fallen {} [{}] points {}",
            all.len(),
            all.join("; "),
            self.heir_points()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::entity::ItemKind;
    use crate::world::{Interaction, InteractionTarget};

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A warrior, dead in the crypt of the practice field's first
    /// barrow with a sword in the hand; and where they fell.
    fn dead_under_the_barrow() -> (World, GridPos, ItemId) {
        let mut w = World::new_practice(
            7,
            "Ansa",
            Background::Warrior.character(),
            Some(Background::Warrior),
        );
        let level = &w.levels[1];
        let fell = (0..level.height)
            .flat_map(|y| (0..level.width).map(move |x| (x, y)))
            .map(|(x, y)| GridPos::new(1, x, y))
            .find(|p| {
                w.is_passable(*p)
                    && w.actor_at(*p).is_none()
                    && w.levels[1]
                        .cell(p.x, p.y)
                        .is_some_and(|c| c.structures.is_empty())
            })
            .expect("a floor under the barrow");
        w.player_mut().pos = fell;
        // Whatever a warrior comes with, this one died sword in hand.
        if let Some(held) = w.player().equipment[EquipSlot::MainHand.index()] {
            w.detach(held);
            w.items[held.0 as usize].location = ItemLocation::Gone;
        }
        let sword = w.spawn_item(ItemKind::Sword, ItemLocation::Equipped(EquipSlot::MainHand));
        w.die("Killed by a test".into(), &mut Vec::new());
        (w, fell, sword.expect("a sword"))
    }

    #[test]
    fn aftermath_repeats_only_evidence_before_death_and_points_to_the_same_mark() {
        use crate::check::{resolve, Difficulty};
        use crate::rules::Skill;
        let (mut w, at, _) = dead_under_the_barrow();
        w.camp.banked = 125;
        let before = w.clone();
        let roll = |skill| {
            Event::Check(resolve(
                &w.player().character,
                skill,
                Difficulty::Hard,
                vec![],
                (1, 1),
            ))
        };
        let events = [
            roll(Skill::Dodge),
            Event::Died("Killed by a test".into()),
            roll(Skill::Brawn),
        ];
        let report = w.aftermath(&events).unwrap();
        assert!(report.moment.contains("Dodge") && report.moment.contains("12"));
        assert!(!report.moment.contains("Brawn"));
        assert!(report.site.contains("level 1"));
        assert!(report.gear.iter().any(|name| name.contains("sword")));
        assert!(report.remains.contains("12.5 silver"));
        assert!(report
            .remains
            .contains(&format!("{} points", w.heir_points())));
        assert!(report.choice.contains("{M}") && report.choice.contains("another mound"));
        assert_eq!(w, before, "reading the report leaves the world alone");
        heir(&mut w);
        assert!(w.marks().iter().any(|m| m.pos == at));
        assert!(w.aftermath(&events).is_none());
    }

    #[test]
    fn the_final_blow_uses_the_recorded_defence_even_after_the_fight() {
        use crate::fight::{Blow, Impact};
        let (w, _, _) = dead_under_the_barrow();
        let roll = crate::combat::resolve_attack("strike".into(), vec![], 4, (6, 2));
        let mut events = Vec::new();
        w.record_attack(
            ActorId(1),
            ActorId::PLAYER,
            Blow::Strike,
            &roll,
            &mut events,
        )
        .finish(&mut events, Impact::Fell);
        events.push(Event::Died("a blow".into()));
        let report = w.aftermath(&events).unwrap();
        assert!(report.moment.contains("Attack 8 against Defence 4"));
    }

    #[test]
    fn spared_report_offers_resupply_without_promising_a_successor_or_a_camp_map() {
        let (mut w, _, _) = dead_under_the_barrow();
        w.set_forgiving(true);
        w.player_mut().pos = w.camp_bed.unwrap();
        let report = w.aftermath(&[]).unwrap();
        assert!(report.moment.contains("stamina"));
        assert!(report.remains.contains("one dressed serious wound"));
        assert!(!report.remains.contains("points"));
        assert!(report.choice.contains("outfitter") && !report.choice.contains("{M}"));
        assert!(report.go_on.contains("dawn"));
        w.wake_spared();
        w.qa_die("a second fall");
        let empty = w.aftermath(&[]).unwrap();
        assert!(empty.gear.is_empty());
        assert!(empty.choice.contains("no gear"));
    }

    fn heir(w: &mut World) -> Vec<Event> {
        w.next_looter(
            "Bera",
            Background::Thief.character(),
            Some(Background::Thief),
        )
    }

    fn stand_by(w: &mut World, at: GridPos) {
        let beside = Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .expect("room beside it");
        w.player_mut().pos = beside;
        w.player_mut().dread = 0;
        w.refresh_sight();
    }

    #[test]
    fn returning_to_the_tent_after_death_discards_the_old_injury_clock() {
        use crate::wound::{Location, Severity};
        let background = Background::Warrior;
        let mut w = World::new_practice(7, "Ansa", background.character(), Some(background));
        w.add_wound(Location::Head, Severity::Light, &mut Vec::new());
        assert!(w.recovery[0].is_some());
        w.die("A fall".into(), &mut Vec::new());
        let mut spared = w.clone();
        spared.set_forgiving(true);
        let day = (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS) * crate::schedule::TURN;
        let treated = spared.time();
        spared.wake_spared();
        assert!(spared.time() > treated);
        assert_eq!(spared.recovery, [Some(treated + 3 * day)]);
        heir(&mut w);
        assert!(w.recovery.is_empty());
    }

    #[test]
    fn the_next_looter_wakes_in_the_same_camp_and_the_body_lies_where_it_fell() {
        let (mut w, fell, sword) = dead_under_the_barrow();
        w.meetings.met.insert("smith".into());
        w.enjoy_fine_meal();
        assert_eq!(w.player().character.mood_check(), 1);
        w.larder.hunger = 1;
        w.larder.thirst = 1;
        w.guests.tutorial = crate::tutorial::Tutorial::Offer;
        let chalked = w.marks.len();
        let visit = w.camp.visit;
        let said = messages(&heir(&mut w));
        assert!(
            said.contains("Ansa") && said.contains("marked the place"),
            "{said}"
        );
        assert!(w.death().is_none());
        assert!(w.at_camp());
        assert!(w.meetings.met.is_empty());
        assert_eq!(w.mood(), 0);
        assert_eq!(w.player().character.mood_check(), 0);
        assert!(w.guide_waiting());
        let p = w.player();
        assert_eq!(p.name, "Bera");
        assert!(p.alive);
        assert_eq!(p.character, Background::Thief.character());
        assert_eq!(w.funds(), Background::Thief.silver() * 10);
        assert_eq!(w.camp.visit, visit + 1);
        assert!(w.player_bag().is_some(), "a kit of their own");
        assert_eq!(
            crate::light::turn_of_day(w.turn()),
            0,
            "they come in at dawn"
        );

        let f = &w.legacy().fallen[0];
        assert_eq!(
            (f.name.as_str(), f.rest, f.pos),
            ("Ansa", Rest::Lying, fell)
        );
        assert_eq!(f.background, Some(Background::Warrior));
        assert_eq!(f.wielded, Some(sword));
        let body = w.structure(f.body);
        assert_eq!(body.kind, StructureKind::DeadLooter);
        assert_eq!(body.pos, fell);
        // The sword is with the body, in it or beside it.
        match w.item(sword).location {
            ItemLocation::Container(c) => assert_eq!(Some(c), f.pack),
            ItemLocation::Ground(p) => assert_eq!(p, fell),
            other => panic!("the sword is {other:?}"),
        }
        assert_eq!(w.marks.len(), chalked + 1);
        assert_eq!(w.marks.last().unwrap().pos, fell);
    }

    /// Decision 9.5: in a forgiving world the looter wakes in camp at
    /// dawn with one serious wound and nothing; the sword lies with a
    /// body that never gets up, and the looter keeps who they were.
    #[test]
    fn a_forgiving_world_wakes_the_looter_in_camp_with_nothing() {
        let (mut w, fell, sword) = dead_under_the_barrow();
        assert!(w.wake_spared().is_empty(), "an unforgiving world does not");
        assert!(w.death().is_some());
        w.set_forgiving(true);
        w.sorcery.marks = 1;
        w.meetings.met.insert("smith".into());
        w.enjoy_fine_meal();
        w.guests.tutorial = crate::tutorial::Tutorial::Offer;
        w.rituals.bag.pact = true;
        let said = messages(&w.wake_spared());
        assert!(!w.blood_pact());
        assert!(said.contains("Ansa wakes in the tent"), "{said}");
        assert!(w.death().is_none());
        assert!(w.at_camp());
        let p = w.player();
        assert_eq!(p.name, "Ansa");
        assert!(p.alive);
        let mut expected = Background::Warrior.character();
        expected.set_mood_check(1);
        assert_eq!(p.character, expected);
        assert_eq!(p.dread, 0);
        assert_eq!(p.health.wounds.len(), 1);
        assert_eq!(p.health.wounds[0].severity, crate::wound::Severity::Serious);
        assert!(p.health.wounds[0].treated && !p.health.is_bleeding());
        assert!(p.health.dying.is_none());
        assert!(w.carried_items().is_empty(), "nothing of what they had");
        assert!(w.meetings.met.contains("smith"));
        assert_eq!(w.mood(), 2);
        assert!(w.guide_waiting());
        assert_eq!(w.sorcery.marks, 1, "marks are kept");
        assert_eq!(crate::light::turn_of_day(w.turn()), 0, "at dawn");
        let f = &w.legacy().fallen[0];
        assert_eq!((f.rest, f.pos), (Rest::Spared, fell));
        assert_eq!(w.marks.last().unwrap().pos, fell);
        match w.item(sword).location {
            ItemLocation::Container(c) => assert_eq!(Some(c), f.pack),
            ItemLocation::Ground(p) => assert_eq!(p, fell),
            other => panic!("the sword is {other:?}"),
        }
        // Restock after restock, it never gets up.
        for _ in 0..40 {
            w.fallen_restock(&mut Vec::new());
            assert!(w.legacy().fallen[0].risen.is_none());
        }
        assert!(matches!(
            w.legacy().fallen[0].rest,
            Rest::Spared | Rest::Stripped
        ));
        assert!(!w.qa_raise_fallen());
    }

    /// The milestone's done line, the first half: a second looter walks
    /// to where the first died and takes back their sword.
    #[test]
    fn a_second_looter_takes_back_the_sword_of_the_first() {
        let (mut w, fell, sword) = dead_under_the_barrow();
        heir(&mut w);
        assert!(!w.carried_items().contains(&sword));
        stand_by(&mut w, fell);
        let body = w.legacy().fallen[0].body;
        let offered = w.interactions_at(fell);
        assert!(offered.contains(&(InteractionTarget::Structure(body), Interaction::LayOut)));
        let bag = w.player_bag().expect("a bag");
        if !w.move_to_container(sword, bag, None) {
            // No room: it goes in the hand.
            w.detach(sword);
            w.reattach(sword, ItemLocation::Equipped(EquipSlot::OffHand), None);
        }
        assert!(w.carried_items().contains(&sword));
        assert_eq!(w.item(sword).kind, ItemKind::Sword);
    }

    /// The second half: or meets them wearing it.
    #[test]
    fn a_looter_left_under_the_barrows_gets_up_in_their_own_gear_and_is_put_down_again() {
        let (mut w, fell, sword) = dead_under_the_barrow();
        heir(&mut w);
        assert!(w.raise_fallen(0));
        let f = w.legacy().fallen[0].clone();
        assert_eq!(f.rest, Rest::Risen);
        let risen = f.risen.expect("it walks");
        let it = w.actor(risen);
        assert_eq!(
            (it.kind, it.name.as_str(), it.pos),
            (ActorKind::RisenLooter, "Ansa", fell)
        );
        assert!(w.structure(f.body).gone, "nothing lies there now");
        assert!(matches!(w.item(sword).location, ItemLocation::Container(_)));
        let said = w.risen_sight(risen).expect("known on sight");
        assert!(said.contains("Ansa") && said.contains("sword"), "{said}");
        // It is not rolled for again while it walks.
        assert_eq!(w.fallen_restock(&mut Vec::new()), 0);

        // Put down, it is a body again where it fell this time, and
        // stays one.
        let stats = ActorKind::RisenLooter.stats().expect("a row");
        let mut events = Vec::new();
        w.hurt_creature(risen, stats.hits, &mut events);
        let said = messages(&events);
        assert!(said.contains("It is Ansa again"), "{said}");
        let f = w.legacy().fallen[0].clone();
        assert_eq!((f.rest, f.risen), (Rest::Stilled, None));
        assert_eq!(w.structure(f.body).kind, StructureKind::DeadLooter);
        assert_eq!(w.structure(f.body).container, f.pack);
        assert_eq!(
            w.item(sword).location,
            ItemLocation::Container(f.pack.unwrap())
        );
        for _ in 0..10 {
            w.fallen_restock(&mut Vec::new());
        }
        assert_eq!(w.legacy().fallen[0].rest, Rest::Stilled);
    }

    #[test]
    fn a_body_lies_a_while_and_then_rises_or_is_stripped_and_the_marked_always_rise() {
        // Every outcome comes up over enough seeds, and none before
        // the body has lain its passes.
        let (mut rose, mut stripped) = (0, 0);
        for seed in 0..40u64 {
            let (mut w, _, sword) = dead_under_the_barrow();
            heir(&mut w);
            w.play_rng = crate::rng::Rng::new(seed);
            let passes = w.legacy().fallen[0].passes;
            assert_eq!(passes, 1, "the night the next looter came in");
            assert_eq!(w.legacy().fallen[0].rest, Rest::Lying);
            for _ in 0..12 {
                w.fallen_restock(&mut Vec::new());
            }
            match w.legacy().fallen[0].rest {
                Rest::Risen => rose += 1,
                Rest::Stripped => {
                    stripped += 1;
                    assert_eq!(w.item(sword).location, ItemLocation::Gone);
                }
                other => panic!("after twelve passes the body is {other:?}"),
            }
        }
        assert!(rose > 8 && stripped > 4, "rose {rose}, stripped {stripped}");

        // Three marks: up at the first chance, and as a wight.
        let (mut w, _, _) = dead_under_the_barrow();
        w.sorcery.marks = 3;
        heir(&mut w);
        assert_eq!(w.sorcery.marks, 0, "the marks were the dead looter's");
        assert_eq!(w.fallen_restock(&mut Vec::new()), 1);
        let risen = w.legacy().fallen[0].risen.expect("it walks");
        assert_eq!(w.actor(risen).kind, ActorKind::Wight);

        // Under the sky nothing gets up.
        for seed in 0..10u64 {
            let mut w = World::new_practice(
                7,
                "Ansa",
                Background::Warrior.character(),
                Some(Background::Warrior),
            );
            w.die("Killed by a test".into(), &mut Vec::new());
            heir(&mut w);
            w.play_rng = crate::rng::Rng::new(seed);
            for _ in 0..12 {
                assert_eq!(w.fallen_restock(&mut Vec::new()), 0);
            }
            assert_ne!(w.legacy().fallen[0].rest, Rest::Risen);
        }
    }

    #[test]
    fn a_body_laid_out_under_stones_stays_down_and_gives_up_what_it_carried() {
        let (mut w, fell, sword) = dead_under_the_barrow();
        heir(&mut w);
        stand_by(&mut w, fell);
        w.player_mut().dread = 3;
        let body = w.legacy().fallen[0].body;
        let turn = w.turn();
        let events = w.perform(Action::Interact(
            InteractionTarget::Structure(body),
            Interaction::LayOut,
        ));
        let said = messages(&events);
        assert!(said.contains("heap stones over them"), "{said}");
        assert_eq!(w.turn() - turn, rules().lay_turns as u64);
        assert_eq!(w.structure(body).kind, StructureKind::Grave);
        assert_eq!(w.legacy().fallen[0].rest, Rest::Buried);
        assert_eq!(w.item(sword).location, ItemLocation::Ground(fell));
        assert_eq!(w.player().dread, 3 - rules().lay_dread);
        assert!(!w.can_lay_out(body));
        for _ in 0..12 {
            assert_eq!(w.fallen_restock(&mut Vec::new()), 0);
        }
        assert_eq!(w.legacy().fallen[0].rest, Rest::Buried);
    }

    #[test]
    fn later_looters_have_more_to_spend_once_the_camp_has_walked_farther() {
        let mut w = World::new_region_game(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
            &mut |_| {},
        );
        assert_eq!(w.heir_points(), crate::rules::CREATION_POINTS);
        let region = w.region.as_mut().unwrap();
        region.slots[5].visited = true;
        assert_eq!(
            w.heir_points(),
            crate::rules::CREATION_POINTS + rules().ring_bonus
        );
        w.region.as_mut().unwrap().slots[10].visited = true;
        assert_eq!(
            w.heir_points(),
            crate::rules::CREATION_POINTS + 2 * rules().ring_bonus
        );
        // An act of the story counts as much as a ring, and the two do
        // not add up past the most.
        w.story.act = 3;
        w.region.as_mut().unwrap().slots[5].visited = false;
        w.region.as_mut().unwrap().slots[10].visited = false;
        assert_eq!(
            w.heir_points(),
            crate::rules::CREATION_POINTS + 2 * rules().act_bonus
        );
        w.region.as_mut().unwrap().slots[10].visited = true;
        assert_eq!(
            w.heir_points(),
            crate::rules::CREATION_POINTS + rules().most_bonus
        );
        w.story.act = 1;
        // The region, and what is known of it, are the next looter's too.
        w.learn_field(1);
        w.die("Killed by a test".into(), &mut Vec::new());
        heir(&mut w);
        assert_eq!(w.field_rows().len(), 2);
        assert!(w.region().unwrap().slots[10].visited);
    }

    /// A living warrior in camp, with a sword in the hand.
    fn living_in_camp() -> World {
        let mut w = World::new_practice(
            7,
            "Ansa",
            Background::Warrior.character(),
            Some(Background::Warrior),
        );
        w.start_at_camp(30);
        w
    }

    #[test]
    fn a_living_looter_gives_the_barrows_up_and_sits_with_the_old_diggers() {
        use crate::camp::{Deal, RumourTier, Trader};
        let mut w = living_in_camp();
        let level = w.camp.level.unwrap();
        let had = w.carried_items();
        assert!(!had.is_empty());
        let visit = w.camp.visit;
        assert_eq!(w.cannot_retire(), None);

        // Asked of the keeper, it changes nothing by itself.
        let keeper = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Keeper))
            .map(|(_, s)| s.pos)
            .unwrap();
        stand_by(&mut w, keeper);
        let events = w.perform(Action::Deal(Deal::Retire));
        assert!(events.contains(&Event::Retiring));
        assert!(w.camp.retired.is_empty() && w.player().name == "Ansa");

        let said = messages(&w.retire(
            "Bera",
            Background::Thief.character(),
            Some(Background::Thief),
        ));
        assert!(
            said.contains("Ansa") && said.contains("rumour table"),
            "{said}"
        );
        assert!(w.death().is_none() && w.legacy.fallen.is_empty());
        assert_eq!(w.player().name, "Bera");
        assert_eq!(w.player().pos, w.camp_bed.unwrap());
        assert_eq!(w.camp.visit, visit + 1);
        assert_eq!(w.camp.retired.len(), 1);
        assert_eq!(w.camp.retired[0].name, "Ansa");
        assert_eq!(w.camp.retired[0].background, Some(Background::Warrior));
        // Nothing of the old looter's is on the new one, and all of it
        // is in the tent: in the chest, or on the ground by the bed.
        let chest = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Chest && s.pos.level == level)
            .and_then(|(_, s)| s.container)
            .unwrap();
        let carried = w.carried_items();
        for item in &had {
            assert!(!carried.contains(item));
            match w.item(*item).location {
                ItemLocation::Container(c) => assert_eq!(c, chest),
                ItemLocation::Ground(p) => assert_eq!(p, w.camp_bed.unwrap()),
                other => panic!("{other:?}"),
            }
        }
        assert!(!carried.is_empty(), "the new looter has a kit of their own");

        // The old hand stands by the rumour table, once, however often
        // the camp is looked over.
        w.seat_old_hands();
        let table = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Diggers))
            .map(|(_, s)| s.pos)
            .unwrap();
        let stands: Vec<GridPos> = w
            .structures()
            .filter(|(_, s)| s.kind == StructureKind::OldHand(0))
            .map(|(_, s)| s.pos)
            .collect();
        assert_eq!(stands.len(), 1);
        assert!(stands[0].distance(table) <= 4 && stands[0].level == level);
        assert_eq!(w.old_hand(0).map(|r| r.name.as_str()), Some("Ansa"));

        // Walking into them is a greeting, and the diggers' list has a
        // row for them: once a visit, for twenty.
        stand_by(&mut w, stands[0]);
        let old = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::OldHand(0))
            .map(|(id, _)| id)
            .unwrap();
        let events = w.perform(Action::Interact(
            InteractionTarget::Structure(old),
            Interaction::Talk,
        ));
        assert!(messages(&events).contains("Ansa: \""));
        assert!(events.contains(&Event::Trade(Trader::Diggers)));
        let row = w
            .offers(Trader::Diggers)
            .into_iter()
            .find(|o| o.deal == Deal::AskOldHand(0))
            .expect("a row for the old hand");
        assert!(row.label.contains("Ansa") && row.live && row.price == Some(200));
        let purse = w.funds();
        let events = w.perform(Action::Deal(Deal::AskOldHand(0)));
        assert!(
            messages(&events).contains("Ansa: \""),
            "{}",
            messages(&events)
        );
        assert_eq!(w.funds(), purse - 200);
        let told = w.camp.rumours.last().expect("something told");
        assert_eq!(told.tier, RumourTier::OldHand);
        // Not twice on one visit, and not against the diggers' three.
        assert_eq!(w.camp.told, 0);
        let events = w.perform(Action::Deal(Deal::AskOldHand(0)));
        assert!(messages(&events).contains("said their piece"));
        assert_eq!(w.funds(), purse - 200);
        w.camp.visit += 1;
        w.camp.banked = 10_000;
        assert!(w
            .offers(Trader::Diggers)
            .iter()
            .any(|o| o.deal == Deal::AskOldHand(0) && o.live));
    }

    #[test]
    fn nobody_retires_owing_or_out_in_the_field() {
        let mut w = living_in_camp();
        w.camp.debt = 3;
        assert!(w.cannot_retire().unwrap().contains("keeper"));
        assert!(w
            .retire("Bera", Background::Thief.character(), None)
            .is_empty());
        assert_eq!(w.player().name, "Ansa");
        w.camp.debt = 0;
        w.hire.owed = 4;
        assert!(w.cannot_retire().unwrap().contains("hired"));
        w.hire.owed = 0;
        let field = GridPos::new(0, 5, 5);
        w.player_mut().pos = field;
        assert!(w.cannot_retire().unwrap().contains("camp"));
        // The dead do not retire.
        let (dead, _, _) = dead_under_the_barrow();
        assert!(dead.cannot_retire().is_some());
    }

    #[test]
    fn the_retired_are_known_in_every_field_of_the_region() {
        let mut w = World::new_region_game(
            3,
            "Ansa",
            Background::Warrior.character(),
            Some(Background::Warrior),
            &mut |_| {},
        );
        w.no_wandering = true;
        w.travel(&mut Vec::new());
        assert_eq!(w.cannot_retire(), None);
        w.retire(
            "Bera",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        assert_eq!(w.camp.retired.len(), 1);
        let dir =
            std::env::temp_dir().join(format!("dungeon-blade-retired-{}", std::process::id()));
        crate::save::save(&dir, &w).expect("saves");
        let back = crate::save::load(&dir).expect("loads");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(back.camp.retired, w.camp.retired);
        // In another field's camp the same old hand has a seat.
        w.learn_field(2);
        let to = w
            .region()
            .unwrap()
            .slots
            .iter()
            .position(|s| s.known && !s.visited)
            .expect("a field to walk to");
        let post = w
            .structures()
            .find(|(_, s)| !s.gone && s.kind == StructureKind::Signpost)
            .map(|(_, s)| s.pos)
            .unwrap();
        stand_by(&mut w, post);
        let mut shelf = crate::region::MemoryShelf::default();
        crate::region::move_field(&mut w, to, &mut shelf, &mut |_| {}).expect("walks");
        assert_eq!(w.camp.retired.len(), 1);
        let level = w.camp.level.unwrap();
        assert_eq!(
            w.structures()
                .filter(|(_, s)| s.kind == StructureKind::OldHand(0) && s.pos.level == level)
                .count(),
            1
        );
    }
}
