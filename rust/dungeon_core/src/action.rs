//! The one way into the simulation.
//!
//! The front end hands [`World::perform`] an [`Action`] for the player. The
//! world checks it, charges its cost in time, lets every other actor act
//! until the player is due again, and returns what happened as a list of
//! [`Event`]s. An action that cannot be done costs nothing.

use crate::actor::ActorId;
use crate::check::{self, Difficulty};
use crate::container::ContainerId;
use crate::drop::Footing;
use crate::entity::{EquipSlot, ItemId, ItemLocation, OpenState};
use crate::entity::{StructureId, StructureKind, Stuck};
use crate::fight::{Blow, Pending};
use crate::geom::{Dir8, GridPos};
use crate::homes::HomePart;
use crate::noise::{loud, Sound};
use crate::perk::Perk;
use crate::rules::Skill;
use crate::schedule;
use crate::task::{Job, Pace};
use crate::world::{Event, Interaction, InteractionTarget, World};

/// Where a dragged item is put down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ItemDest {
    /// Into a storage, at a cell or the first free spot.
    Container(ContainerId, Option<(u32, u32)>),
    Equip(EquipSlot),
    /// On the ground under the player.
    Ground,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Action {
    Move(Dir8),
    /// Stand still for one turn.
    Wait,
    Interact(InteractionTarget, Interaction),
    MoveItem(ItemId, ItemDest),
    /// Stand ready for a turn: +2 Defence until the next action.
    Guard,
    /// Back off a tile with the guard up: no free strikes from what is
    /// left behind, for a point of stamina (none with Dodge 4).
    StepBack(Dir8),
    /// Work on the worst wound with Healing and bandages.
    Treat,
    /// Roll the lower die of the last failed roll again, for 3 stamina.
    Push,
    /// A quiet step: two turns, and creatures that could see the looter
    /// must first beat their Stealth.
    Sneak(Dir8),
    /// A running step: half the time, a point of stamina, and heard
    /// further off.
    Run(Dir8),
    /// Five turns going over the eight tiles around with Detection.
    Search,
    /// Three turns keeping still to hear what moves nearby.
    Listen,
    /// One more turn of the long job in hand.
    Continue,
    /// Lay the job down.
    Stop,
    /// Sit and rest until rested or disturbed.
    Rest,
    /// Choose to go about things carefully, as usual, or in a hurry.
    SetPace(Pace),
    /// Turn an item on its side in the grid.
    Rotate(ItemId),
    /// Halve a stack.
    Split(ItemId),
    /// Do business with one of the camp's people.
    Deal(crate::camp::Deal),
    /// Walk to a remembered cell of this level by the way that is known.
    Travel(i32, i32),
    /// Chalk a mark on the stone underfoot.
    Chalk,
    /// Try something with the gang in front of the looter.
    Parley(crate::faction::Approach),
    /// Tell a hired hand, by their place on the roll, what to do.
    Order(u8, crate::hire::Order),
    /// Take the stair the looter stands on.
    TakeStair,
    /// Perform a rite the looter knows.
    Rite(crate::rite::RiteId, crate::rite::RiteChoice),
    /// Read a scroll through, to learn the rite on it.
    Study(ItemId),
    /// Send the bound whisperer to look into the next room.
    AskScout,
    /// Gather an ingredient from what is in reach.
    Gather(crate::brew::Gather),
    /// Start a batch of a recipe, or go on with the one half made.
    Make(crate::brew::RecipeId),
    /// Drink, swallow or pour out a carried thing.
    UseItem(ItemId),
    /// Look over the seal of a testament without breaking it.
    Judge(ItemId),
    /// Break a testament open and read it.
    ReadTestament(ItemId),
    /// Set a trap of the looter's own on the floor underfoot.
    SetSnare(crate::snare::Snare),
    /// Take the trail to a field of the region from the camp's signpost.
    /// The world can only walk to the field it holds: the game moves
    /// the looter to another with [`crate::region::move_field`].
    TakeWay(u8),
    /// Pour a line of ghost salt across the tile underfoot.
    LaySalt,
    /// Work a carried thing back a step toward sound, away from the
    /// forge (the Field repair perk).
    Mend(ItemId),
    /// Gather the contents of the equipped bag to one side.
    TidyBag,
    /// Commit to a checked reply. Browsing the conversation costs nothing.
    Reply(crate::dialogue::Challenge),
    /// Ask a camp speaker their one checked question.
    Confide(crate::Trader),
    BargainWith(crate::burglars::Partner, crate::burglars::Offer),
    AnswerGhost(u32, crate::voices::Choice),
    DivideSilver(usize, crate::silver::Answer),
    AnswerGuide(crate::tutorial::Choice),
    AskFighter(crate::varashi::Choice),
    KeepFinds(usize, u32, crate::silver::Answer),
    Meet(crate::meetings::Contact),
    /// Explicit shovel use. Walking or using a bare tile never starts work.
    Dig(GridPos),
    Spell(crate::spells::Spell, crate::spells::Aim, Option<ItemId>),
    StudySpell(ItemId, crate::spells::Spell),
    /// Only in replays from before trainers were paid in silver, as
    /// [`crate::Deal::Raise`] is.
    TrainSchool(crate::spells::School),
    Liquid(crate::liquids::LiquidAction),
    Undead(crate::necro::Command),
    DismissArcane(crate::spells::Spell),
    Ritual(crate::ritual::RitualAction),
    /// What is asked of the king once his daughter is home.
    Audience(crate::audience::Ask),
    /// Say something that is remembered, rolls dice or does something.
    Say(crate::talk::Key),
    /// Use the Dungeon Blade for something other than a blow.
    Blade(crate::blade::BladeAct),
    /// Walk to a hexagon of the country beside the one the looter is on.
    /// From a signpost this is how they set out.
    Cross(crate::country::Hex),
    /// Go in at the camp's gate or into the field the looter stands by.
    ComeIn,
    /// Answer what stands in the way, by the place of the answer.
    AnswerRoad(u8),
    /// Sleep out in the country until the dawn.
    Bivouac,
    /// Look for herbs on the hexagon the looter stands on in the country.
    Forage,
    /// Pay a trainer for one step of a rating.
    Learn(crate::trainer::Teacher, crate::Rating),
    /// Settle something with one of the households out in the country.
    Home(crate::homes::HomeDeal),
    /// Make a fuss of the dog.
    Scratch,
    /// Get up on a horse or a mule, or see to one.
    Beast(crate::beasts::BeastAct),
    /// A vial or a flask: smelled at, thrown, poured (`potions.rs`).
    Potion(crate::potions::PotionAct),
    /// Answer a named adventurer on the first cairn field.
    AnswerWalker(usize, crate::field_talk::Answer),
    /// Leave the first field for its own hex on the country map.
    LeaveCairns,
}

/// Costs in hundredths of a turn.
pub mod cost {
    pub const FREE: u32 = 0;
    pub const STEP: u32 = 100;
    pub const WAIT: u32 = 100;
    pub const OPEN_CLOSE: u32 = 100;
    /// Picking up, per item, so "Take all" on a pile is a slow choice.
    pub const TAKE: u32 = 100;
    /// Moving an item between hands, pack, storage and ground.
    pub const MOVE_ITEM: u32 = 100;
    /// Taking something from the pack with an enemy adjacent.
    pub const MOVE_ITEM_IN_A_FIGHT: u32 = 200;
    /// Striking a light with flint and steel.
    pub const LIGHT_FLINT: u32 = 300;
    /// Lighting from something already burning.
    pub const LIGHT_FLAME: u32 = 100;
    /// One attempt at forcing a stuck door.
    pub const FORCE_DOOR: u32 = 500;
    pub const REFILL: u32 = 200;
    /// A sneaking step, and one with Stealth at 4 (Soft step).
    pub const SNEAK: u32 = 200;
    pub const SNEAK_SOFT: u32 = 150;
    pub const SEARCH: u32 = 500;
    pub const LISTEN: u32 = 300;
    /// Breaking a chest open, per attempt.
    pub const BREAK: u32 = 1000;
}

/// How a step is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Gait {
    Walk,
    Run,
    /// Backing off with the guard up.
    Back,
    Sneak,
}

impl World {
    /// Carries out a player action and everything that follows from it.
    pub fn perform(&mut self, action: Action) -> Vec<Event> {
        let mut events = Vec::new();
        if self.over.is_some() {
            return events;
        }
        if let Action::DivideSilver(h, answer) = action {
            self.divide(crate::silver::Division::Coin, h, answer, &mut events);
            return events;
        }
        if let Some(topic) = self.silver_question() {
            return vec![Event::Dialogue(topic)];
        }
        if let Action::KeepFinds(h, due, answer) = action {
            if self.by_signpost()
                && self.goods_question() == Some(crate::dialogue::Topic::Goods(h, None))
                && self.goods_due(h) == due
            {
                self.divide(crate::silver::Division::Goods, h, answer, &mut events);
            }
            return events;
        }
        // A conversation costs no time and cannot cancel a guard, push or job.
        if let Action::Meet(who) = action {
            self.remember_meeting(who);
            return events;
        }
        if let Action::Audience(ask) = action {
            self.ask_the_king(ask, &mut events);
            return events;
        }
        if let Action::Say(key) = action {
            self.say_node(key, &mut events);
            self.jobs_settle();
            return events;
        }
        if let Action::AnswerGuide(reply) = action {
            self.answer_guide(reply, &mut events);
            return events;
        }
        if let Action::AnswerGhost(id, reply) = action {
            self.answer_ghost(id, reply, &mut events);
            return events;
        }
        let before_day = self.day();
        let before_turn = self.turn();
        let before_pos = self.player().pos;
        self.loudest = 0;
        self.resting = false;
        self.toiling = false;
        // Anything but carrying on lays the work down.
        if !matches!(
            action,
            Action::Continue
                | Action::Stop
                | Action::SetPace(_)
                | Action::Rotate(_)
                | Action::Split(_)
        ) {
            self.task = None;
            self.travel = None;
        }
        if action != Action::Push {
            self.pending = None;
            let reach = self.wielded().1.tiles() > 1;
            let player = self.player_mut();
            player.guarding = false;
            player.fumbled = false;
            player.reach_ready = reach;
        }
        // Numbed to nothing, the looter can do no more than wait it out.
        let action = if self.player().health.paralysed > 0
            && !matches!(action, Action::Wait | Action::Stop | Action::SetPace(_))
        {
            events.push(Event::Message(
                "You cannot move. The numbness has you.".into(),
            ));
            Action::Wait
        } else {
            action
        };
        // Out in the country only the country's own actions are taken, and
        // nothing of the camp or the field is settled before they come in.
        let country = self.abroad().is_some() || self.road_waits() || World::is_country(action);
        if country {
            self.country_act(action, &mut events);
            if self.abroad().is_some() || self.road_waits() || self.over.is_some() {
                self.settle_dread(&mut events);
                return events;
            }
        }
        let nocked = std::mem::take(&mut self.perks.nocked);
        // In a panic the looter's legs are not the player's to command.
        let spent = if country {
            0
        } else if self.panic_left > 0 && !self.player().health.is_down() {
            self.panic_step(&mut events)
        } else {
            self.panic_left = 0;
            let transfer = !self.at_camp()
                && matches!(
                    action,
                    Action::MoveItem(..)
                        | Action::Split(_)
                        | Action::Interact(
                            _,
                            Interaction::Take | Interaction::TakeAll | Interaction::Lift
                        )
                );
            if transfer {
                self.count_party_finds(false);
            }
            self.hold_tally(action);
            self.beasts_before(action, &mut events);
            let spent = self.resolve(action, &mut events);
            self.settle_tally(&mut events);
            if transfer {
                self.count_party_finds(true);
            }
            spent
        };
        // Quick nock: the step after an arrow is part of the same turn.
        let stepped = matches!(
            action,
            Action::Move(_) | Action::StepBack(_) | Action::Sneak(_) | Action::Run(_)
        ) && self.player().pos != before_pos
            && self.player().pos.level == before_pos.level;
        let spent = if nocked && stepped && spent > 0 {
            events.push(Event::Message(crate::perk::words().say("quick_nock", &[])));
            0
        } else {
            spent
        };
        if spent > 0 {
            // Keeping still or creeping is quiet; anything else is not.
            self.quiet =
                matches!(action, Action::Sneak(_) | Action::Wait | Action::Listen) || self.resting;
        }
        if spent > 0 && self.over.is_none() {
            // Standing still rests; anything else recovers at a walk. The
            // dying and the bleeding get nothing back.
            let resting = action == Action::Wait || self.resting;
            let health = &self.player().health;
            // Toil gives nothing back.
            // Toil gives nothing back, and neither does walking under
            // more than can be carried easily.
            let hauling = !resting
                && matches!(
                    action,
                    Action::Move(_) | Action::Sneak(_) | Action::StepBack(_)
                )
                && self.riding().is_none()
                && self.burden() != crate::carry::Burden::Unburdened;
            if !health.is_down() && !health.is_bleeding() && !self.toiling && !hauling {
                let wind = if self.under(crate::potions::Potion::Vigour) {
                    3
                } else {
                    1
                };
                self.player_mut()
                    .recover(spent.div_ceil(100) * wind, resting);
            }
            self.count_act();
            self.pass_time(spent, &mut events);
            self.bogwalkers_turn();
            self.wanderers_turn(before_turn, &mut events);
            self.wildlife_turn();
            self.finish_work(before_day);
            self.interrupt_task(&mut events);
            self.interrupt_travel(&mut events);
        }
        if before_pos != self.player().pos {
            self.settlement.seated = false;
        }
        if self.at_camp() && (self.day() != before_day || self.camp.level != Some(before_pos.level))
        {
            self.announce_works(&mut events);
        }
        if self.player().health.sore_head && self.turn() >= self.camp.sore_until {
            self.player_mut().health.sore_head = false;
            events.push(Event::Message("Your head has cleared.".into()));
        }
        self.second_wind(&mut events);
        self.perks_home();
        self.refresh_sight();
        self.check_walls(before_pos, &mut events);
        let lessons = self.learn_from(&events);
        events.extend(lessons);
        if before_pos.level != self.player().pos.level
            && self.player().pos.level == crate::field::CRYPTS
        {
            if let Some(note) = self.burial_signs(self.player().pos) {
                events.push(Event::Message(note));
            }
        }
        self.hire_settle(&mut events);
        self.wild_settle(spent, &mut events);
        self.bush_settle(spent, &mut events);
        self.dog_settle(spent, &mut events);
        self.beasts_settle(spent, &mut events);
        self.notice_prints(&mut events);
        self.notice_spots(&mut events);
        self.note_beasts_in_sight();
        // Nothing of the quests or the story lies in the open country.
        let field = self.in_the_wild().is_none();
        if field {
            self.vergevil_settle(&mut events);
            self.elven_settle(&mut events);
        }
        self.blade_settle(before_pos, &mut events);
        if field {
            self.below_settle(&mut events);
            self.gate_settle(&mut events);
            self.deep_talk_settle(&mut events);
        }
        self.jobs_settle();
        self.odrun_settle(&mut events);
        self.finch_settle(&mut events);
        self.deep_settle(&mut events);
        self.lord_settle(&mut events);
        self.hand_settle(&mut events);
        self.haunt_settle(&mut events);
        self.settle_dread(&mut events);
        if field {
            self.story_settle(&mut events);
            self.depths_settle(&mut events);
            self.ending_settle(&mut events);
        }
        self.compact_settle(&mut events);
        self.hints_settle(&mut events);
        self.voice_settle(action, before_turn, &mut events);
        if let Some(topic) = self.silver_question() {
            events.push(Event::Dialogue(topic));
        }
        if field {
            self.tutorial_settle(before_pos, action, &mut events);
        }
        if self.turn() > before_turn
            && before_pos.level == self.player().pos.level
            && (before_pos != self.player().pos || action == Action::Wait)
        {
            if self.at_camp() {
                self.street_hail(&mut events);
            } else if field && self.starter_field() {
                self.field_hail(&mut events);
            }
        }
        events
    }

    /// Applies the player's action and returns its cost.
    fn resolve(&mut self, action: Action, events: &mut Vec<Event>) -> u32 {
        if let Some(cost) = self.mist_action(action, events) {
            return cost;
        }
        if let Some(cost) = self.necro_action(action, events) {
            return cost;
        }
        // The dying can crawl and use what they carry, no more.
        let helpless = matches!(
            action,
            Action::Guard
                | Action::Push
                | Action::Interact(
                    _,
                    Interaction::Force | Interaction::Attack(_) | Interaction::Shove
                )
        );
        if self.player().health.is_down() && helpless {
            events.push(Event::Message(
                "You are dying. Stop the bleeding, crawl, or wait for the end.".into(),
            ));
            return cost::FREE;
        }
        match action {
            Action::Move(dir) => {
                let cost = self.player_step(dir, Gait::Walk, events);
                self.blood_stride(cost)
            }
            Action::StepBack(dir) => self.player_step(dir, Gait::Back, events),
            Action::Sneak(dir) => self.player_step(dir, Gait::Sneak, events),
            Action::Run(dir) => self.player_step(dir, Gait::Run, events),
            Action::Search => self.player_search(events),
            Action::Listen => self.player_listen(events),
            Action::Guard => {
                self.player_mut().guarding = true;
                events.push(Event::Message("You set your feet and wait for it.".into()));
                cost::WAIT
            }
            Action::Treat => self.player_treat(events),
            Action::Push => self.push_roll(events),
            Action::Wait => cost::WAIT,
            Action::Continue if self.task.is_none() && self.travel.is_some() => {
                self.travel_step(events)
            }
            Action::Continue => self.continue_task(events),
            Action::Stop => {
                self.stop_travel(events);
                self.stop_task(events)
            }
            Action::Travel(x, y) => self.start_travel(x, y, events),
            Action::Chalk => self.chalk_mark(events),
            Action::TakeStair => self.player_takes_stair(events),
            Action::Ritual(command) => self.perform_ritual(command, events),
            Action::Rite(rite, choice) => self.perform_rite(rite, choice, events),
            Action::Study(item) => self.study_scroll(item, events),
            Action::AskScout => self.ask_scout(events),
            Action::Gather(what) => self.gather(what, events),
            Action::Make(recipe) => self.start_making(recipe, events),
            Action::UseItem(item) => self.use_item(item, events),
            Action::Judge(item) => self.judge_testament(item, events),
            Action::SetSnare(snare) => self.set_snare(snare, events),
            Action::TakeWay(n) => self.take_trail_to(n as usize, events),
            Action::Mend(item) => self.field_repair(item, events),
            Action::ReadTestament(item) => self.read_testament_item(item, events),
            Action::LaySalt => self.lay_salt(events),
            Action::Parley(approach) => self.player_parley(approach, events),
            Action::Order(hand, order) => self.player_order(hand, order, events),
            Action::Rest => self.start_rest(events),
            Action::Dig(at) => self.start_dig(at, events),
            Action::Spell(s, a, scroll) => self.perform_spell(s, a, scroll, events),
            Action::StudySpell(item, s) => self.study_spell(item, s, events),
            Action::TrainSchool(_) => 0,
            Action::Learn(who, rating) => self.learn(who, rating, events),
            Action::Home(deal) => self.home_deal(deal, events),
            Action::Scratch => self.scratch_dog(events),
            Action::Beast(act) => self.beast_act(act, events),
            Action::Potion(act) => self.resolve_potion(act, events),
            Action::Liquid(a) => self.resolve_liquid(a, events),
            Action::Blade(a) => self.blade_act(a, events),
            Action::Undead(cmd) => self.resolve_undead(cmd, events),
            Action::DismissArcane(s) => self.dismiss_arcane(s, events),
            Action::SetPace(pace) => self.set_pace(pace, events),
            Action::Interact(target, interaction) => {
                self.player_interact(target, interaction, events)
            }
            Action::MoveItem(item, dest) => self.player_move_item(item, dest, events),
            Action::Rotate(item) => self.rotate_item(item, events),
            Action::Split(item) => self.split_stack(item, events),
            Action::TidyBag => self.tidy_bag(events),
            Action::Deal(deal) => self.deal(deal, events),
            Action::Reply(challenge) => self.reply(challenge, events),
            Action::Confide(t) => self.confide(t, events),
            Action::AskFighter(reply) => self.ask_fighter(reply, events),
            Action::BargainWith(who, offer) => self.bargain_with(who, offer, events),
            Action::AnswerWalker(route, answer) => self.answer_walker(route, answer, events),
            Action::Cross(_)
            | Action::LeaveCairns
            | Action::ComeIn
            | Action::AnswerRoad(_)
            | Action::Bivouac
            | Action::Forage => {
                unreachable!("settled in perform")
            }
            Action::AnswerGhost(..)
            | Action::Meet(_)
            | Action::DivideSilver(..)
            | Action::KeepFinds(..)
            | Action::Audience(..)
            | Action::Say(..)
            | Action::AnswerGuide(..) => {
                unreachable!()
            }
        }
    }

    /// A step, or what walking into something does.
    /// A walking step, for a travel order.
    pub(crate) fn player_step_walking(&mut self, dir: Dir8, events: &mut Vec<Event>) -> u32 {
        self.player_step(dir, Gait::Walk, events)
    }

    fn player_step(&mut self, dir: Dir8, gait: Gait, events: &mut Vec<Event>) -> u32 {
        // From the bottom of a pit every way is up, save where something
        // stands at the edge: that is struck at, from below.
        if self.in_pit() {
            let (dx, dy) = dir.delta();
            let edge = self.player().pos.offset(dx, dy);
            if let Some(other) = self.actor_at(edge) {
                if self.actor(other).kind.stats().is_some()
                    && self.hand_of(other).is_none()
                    && !self.player().health.is_down()
                {
                    return self.player_attack(other, Blow::Strike, events);
                }
            }
            return self.climb_out(dir, events);
        }
        // Nobody runs on no wind.
        let run = crate::puzzle::rules().run_stamina;
        let rides = self.riding().is_some();
        let gait = if rides {
            gait
        } else if gait == Gait::Run && self.player().stamina < run {
            events.push(Event::Message(
                "You have no wind left to run on. You walk.".into(),
            ));
            Gait::Walk
        } else {
            gait
        };
        let careful = gait == Gait::Back;
        if let Some(right) = dir.faces_right() {
            self.player_mut().facing_right = right;
        }
        let (dx, dy) = dir.delta();
        let from = self.player().pos;
        let target = from.offset(dx, dy);
        if self.past_the_edge(target) {
            events.push(self.edge_step(target));
            return cost::FREE;
        }
        if self.forbidden_threshold(target) || !self.camp_edge(from, target) {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        if self.table_talk(target) {
            return self.speak_at_table(target, events);
        }
        if let Some(other) = self.actor_at(target) {
            // Walking up to one of a gang that is not at war is talk.
            if let Some(spent) = self.swap_with_hand(other, events) {
                return spent;
            }
            if self.hail(other, events) {
                return cost::FREE;
            }
            if let Some(spent) = self.meet_princess(other, events) {
                return spent;
            }
            if self.meet_at_the_end(other, events) {
                return cost::FREE;
            }
            if self.necro_bump(other, events) {
                return cost::STEP;
            }
            // Walking into a creature strikes at it.
            if self.actor(other).kind.stats().is_some() && !self.player().health.is_down() {
                return self.player_attack(other, Blow::Strike, events);
            }
            events.push(Event::Message(format!(
                "A {} is in the way.",
                self.actor(other).kind.name()
            )));
            return cost::FREE;
        }
        // Held fast: the only way anywhere is through the thing holding on.
        if let Some(holder) = self.held_by() {
            events.push(Event::Message(format!(
                "The {} has hold of you. You try to tear free.",
                self.actor(holder).kind.name()
            )));
            return self.player_shove(holder, events);
        }
        if !self.is_passable(target) && !self.can_swim(target) {
            // Walking into a shut door tries it: opens it, or finds it
            // stuck, or puts a shoulder to one known to be stuck.
            let door = self.levels[target.level]
                .cell(target.x, target.y)
                .and_then(|c| {
                    c.structures
                        .iter()
                        .copied()
                        .find(|s| self.structure(*s).blocks_movement())
                })
                // What passes for wall is wall to whoever walks into it.
                .filter(|s| !self.structure(*s).hidden);
            // Walking into one of the camp's people is a greeting, and
            // into the signpost a setting out.
            if let Some(door) = door {
                match self.structure(door).kind {
                    StructureKind::CampFolk(_)
                    | StructureKind::OldHand(_)
                    | StructureKind::Dweller(_)
                    | StructureKind::Sought(_)
                    | StructureKind::Home(HomePart::Host(_) | HomePart::Door(_)) => {
                        return self.player_interact(
                            InteractionTarget::Structure(door),
                            Interaction::Talk,
                            events,
                        );
                    }
                    StructureKind::Building(_)
                    | StructureKind::BuildingPart
                    | StructureKind::Prop(_)
                    | StructureKind::Landmark(_)
                    | StructureKind::Spot(_)
                    | StructureKind::Home(_)
                    | StructureKind::Signpost => {
                        events.push(Event::Blocked);
                        return cost::FREE;
                    }
                    // Furniture is worked from beside it, with Use.
                    kind if crate::furniture::is_furniture(kind) => {
                        events.push(Event::Blocked);
                        return cost::FREE;
                    }
                    _ => {}
                }
            }
            if let Some(door) = door.filter(|d| self.structure(*d).kind != StructureKind::Door) {
                // Walking into what is in the way sets about it, with
                // the first tool that answers; or says what would.
                let st = self.structure(door);
                if st.kind == StructureKind::Shaft {
                    if st.rope.is_some() {
                        return self.climb(door, events);
                    }
                    if self.best_tool(crate::entity::ItemKind::Rope).is_some() {
                        return self.tie_rope(door, events);
                    }
                } else if let Some(job) = self.jobs_for(door).first().copied() {
                    return self.start_task(door, job, events);
                }
                events.push(Event::Message(self.obstacle_hint(door)));
                return cost::FREE;
            }
            if let Some(door) = door {
                let how = if self.structure(door).stuck == Stuck::Known {
                    Interaction::Force
                } else {
                    Interaction::Open
                };
                return self.player_interact(InteractionTarget::Structure(door), how, events);
            }
            if let Some(spent) = self.sap(target, events) {
                return spent;
            }
            events.push(self.at_the_edge(target).unwrap_or(Event::Blocked));
            return cost::FREE;
        }
        // Nose for it: the gas is smelled before the foot comes down.
        if self.smell_gas(target, dir, events) {
            return cost::FREE;
        }
        // Nobody walks onto a trap they know of. Sneaking, they may
        // pick their way and trust their feet.
        if let Some(name) = self
            .known_trap_ahead(target)
            .filter(|_| gait != Gait::Sneak)
        {
            events.push(Event::Message(format!(
                "There is a {name} there. Disarm it, go round, or sneak onto it and trust your feet."
            )));
            return cost::FREE;
        }
        let forewarned = self.known_trap_ahead(target).is_some();
        if self.mule_balks(target, events) {
            return cost::FREE;
        }
        // The load has its say before the feet do.
        if !rides && !self.haul(events) {
            return cost::FREE;
        }
        // In the saddle it is the beast's to carry, and its wind that goes.
        let burden = if rides {
            crate::carry::Burden::Unburdened
        } else {
            self.burden()
        };
        let gait = if rides && gait == Gait::Run && !self.gallops(events) {
            Gait::Walk
        } else {
            gait
        };
        let threats = self.adjacent_enemies();
        if careful {
            if threats.is_empty() {
                // Nothing to back away from: an ordinary step.
            } else if self.perk(Perk::Sidestep) {
                events.push(Event::Message("You slip back out of reach.".into()));
            } else if self.player().stamina >= 1 {
                self.player_mut().stamina -= 1;
                events.push(Event::Message(
                    "You back off with your guard up (1 stamina).".into(),
                ));
            } else {
                events.push(Event::Message(
                    "You are too spent to back off with any care.".into(),
                ));
                return cost::FREE;
            }
        }
        self.player_mut().pos = target;
        events.push(Event::ActorMoved {
            actor: ActorId::PLAYER,
            from,
            to: target,
        });
        // Turning away from something that is after you gives it a free
        // strike.
        if !careful {
            for enemy in threats {
                // One in the middle of a heavy move has no hand free.
                let busy = self.is_winding_up(enemy) || self.is_open(enemy);
                if !busy && !self.actor(enemy).pos.is_adjacent(target) {
                    self.creature_attack(enemy, true, events);
                }
            }
        }
        if gait == Gait::Run && !rides {
            self.player_mut().stamina -= run;
        }
        let pace = match gait {
            Gait::Sneak if self.perk(Perk::SoftStep) => cost::SNEAK_SOFT,
            Gait::Sneak => cost::SNEAK,
            Gait::Run => cost::STEP / 2,
            _ => cost::STEP,
        };
        let step = if rides {
            pace
        } else {
            self.step_time(pace, burden)
        };
        // On a day of rain the crypts' shallows rise and drag at the legs.
        let step = if self.rain_in_the_shallows(target) {
            step * crate::road::rules().rain_wade_percent / 100
        } else {
            step
        };
        let step = step * self.wild_pace(target) / 100 * self.step_percent(target) / 100;
        // Every step is heard, mail most of all.
        let (sound, loudness) = match gait {
            Gait::Sneak => (Sound::SneakStep, loud::SNEAK),
            Gait::Run => (
                Sound::Step,
                loud::WALK + crate::puzzle::rules().run_loudness,
            ),
            _ => (Sound::Step, loud::WALK),
        };
        let sound = if rides { Sound::Hooves } else { sound };
        let mut loudness = loudness + self.worn_loud() + self.hooves_loud();
        // Spore lung coughs at every step.
        if self.player().health.spore_lung {
            loudness += crate::roster::SPORE_NOISE;
        }
        if burden != crate::carry::Burden::Unburdened {
            loudness = loudness.max(crate::carry::BURDENED_STEP + self.worn_loud());
        }
        if !self.leaves_no_mark() {
            self.make_noise(target, loudness, sound, ActorId::PLAYER, true, events);
        }

        self.swum(from, events);
        self.take_way(target, events);
        if self.player().pos == target {
            self.tread(from, forewarned, events);
            if gait == Gait::Run {
                self.runs_on_caltrops(events);
            }
        }
        if self.player().pos == target {
            let how = match gait {
                Gait::Sneak | Gait::Back => Footing::Creep,
                Gait::Walk => Footing::Walk,
                Gait::Run => Footing::Run,
            };
            self.step_out(from, how, events);
        }
        self.glance_about(events);
        self.pass_lurks(events);
        let probing = gait == Gait::Sneak && self.probe_in_hand();
        self.glance_for_traps(probing, events);
        self.glance_for_unmarked(events);
        step
    }

    /// Takes the stair or mound mouth at `at`, if there is one and the
    /// far end is clear: same x and y, on the neighbouring level.
    fn take_way(&mut self, at: GridPos, events: &mut Vec<Event>) -> bool {
        let Some(change) = self.levels[at.level].tile(at.x, at.y).level_change() else {
            return false;
        };
        let new_level = at.level as i32 + change;
        if new_level < 0
            || (new_level as usize) >= self.levels.len()
            || self.camp.level == Some(new_level as usize)
        {
            return false;
        }
        let arrival = GridPos::new(new_level as usize, at.x, at.y);
        // Whatever sits at the foot of the stairs keeps the player
        // on them until it moves off.
        if self.forbidden_threshold(at)
            || self.forbidden_threshold(arrival)
            || self.actor_at(arrival).is_some()
            || self.force_wall(arrival)
        {
            return false;
        }
        self.player_mut().pos = arrival;
        events.push(Event::LevelChanged { down: change > 0 });
        self.make_noise(arrival, 0, Sound::Stairs, ActorId::PLAYER, false, events);
        true
    }

    /// The way to the one stair or mound mouth within a step, if there is
    /// just one and it can be walked onto.
    pub fn stair_beside(&self) -> Option<Dir8> {
        let here = self.player().pos;
        let mut ways = Dir8::ALL.into_iter().filter(|d| {
            let (dx, dy) = d.delta();
            let at = here.offset(dx, dy);
            self.is_passable(at)
                && self.is_remembered(at)
                && self.levels[at.level]
                    .tile(at.x, at.y)
                    .level_change()
                    .is_some()
        });
        let first = ways.next()?;
        ways.next().is_none().then_some(first)
    }

    /// The looter stands on a stair, having come by it or been set
    /// down on it, and takes it without stepping off first.
    fn player_takes_stair(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        if self.levels[here.level]
            .tile(here.x, here.y)
            .level_change()
            .is_none()
        {
            // A step away is near enough: they walk onto it, and down.
            if let Some(dir) = self.stair_beside() {
                return self.player_step_walking(dir, events);
            }
            events.push(Event::Message(
                "There is no stair or way down where you stand.".into(),
            ));
            return cost::FREE;
        }
        if self.player().health.is_down() {
            events.push(Event::Message("You cannot rise.".into()));
            return cost::FREE;
        }
        if self.held_by().is_some() {
            events.push(Event::Message(
                "Something has hold of you. You cannot leave.".into(),
            ));
            return cost::FREE;
        }
        // Leaving something that is after you gives it a free strike.
        for enemy in self.adjacent_enemies() {
            self.creature_attack(enemy, true, events);
        }
        if self.over.is_some() || self.player().health.is_down() {
            return cost::STEP;
        }
        if !self.take_way(here, events) {
            events.push(Event::Message(
                "Something stands in the way at the far end.".into(),
            ));
            return cost::STEP;
        }
        self.glance_about(events);
        cost::STEP * self.walk_percent() / 100
    }

    /// What a step costs the looter at this pace, wounded and laden as
    /// they are.
    fn step_time(&self, pace: u32, burden: crate::carry::Burden) -> u32 {
        pace * self.walk_percent() / 100 * burden.step_percent() / 100
    }

    /// Turns it takes the looter to go so many steps as they are now,
    /// walking, or running for as long as their wind lasts.
    pub(crate) fn turns_to_walk(&self, steps: u32, run: bool) -> u64 {
        let burden = self.burden();
        let wind = crate::puzzle::rules().run_stamina.max(1);
        let fast = if run {
            ((self.player().stamina.max(0) / wind) as u32).min(steps)
        } else {
            0
        };
        let time = fast * self.step_time(cost::STEP / 2, burden)
            + (steps - fast) * self.step_time(cost::STEP, burden);
        time.div_ceil(cost::STEP) as u64
    }

    pub(crate) fn player_interact(
        &mut self,
        target: InteractionTarget,
        interaction: Interaction,
        events: &mut Vec<Event>,
    ) -> u32 {
        if let InteractionTarget::Structure(s) = target {
            let p = self.structure(s).pos;
            let here = self.player().pos;
            if (self.structure(s).hidden && self.structure(s).kind == StructureKind::Coffin)
                || self.covered(p)
                || (here.is_adjacent(p) && !self.camp_edge(here, p))
            {
                events.push(Event::Blocked);
                return cost::FREE;
            }
            if self.guard_claim(s, interaction, events) {
                return cost::FREE;
            }
            if interaction == Interaction::Talk && here.is_adjacent(p) && self.table_talk(p) {
                return self.speak_at_table(p, events);
            }
        }
        match (target, interaction) {
            (InteractionTarget::Walker(pos), Interaction::Talk) => {
                if self.talk_to_villager(pos, events) {
                    return cost::FREE;
                }
                let stranger = self.walker_at(pos).is_none();
                if stranger && self.talk_to_soul(pos, events) {
                    return cost::FREE;
                }
                self.speak_on_road(pos, events)
            }
            (target, Interaction::Outdoors(work)) => self.outdoors(target, work, events),
            (_, Interaction::Palisade(act)) => self.palisade_act(act, events),
            (InteractionTarget::Structure(s), Interaction::SleepHome) => self.sleep_home(s, events),
            (InteractionTarget::Actor(id), Interaction::Talk) => {
                if self.can_hail(id) {
                    self.hail(id, events);
                } else if self.actor(id).kind == crate::ActorKind::LichDragon
                    && self.within_talk(crate::talk::Who::Wyrm)
                {
                    events.push(Event::Dialogue(crate::dialogue::Topic::Below(
                        crate::talk::Who::Wyrm,
                    )));
                } else if let Some(Some(who)) = self.at_the_end(id) {
                    events.push(Event::Dialogue(crate::dialogue::Topic::Below(who)));
                } else {
                    events.push(Event::Blocked);
                }
                cost::FREE
            }
            (InteractionTarget::Structure(s), Interaction::Talk) => {
                let st = self.structure(s);
                match st.kind {
                    StructureKind::CampFolk(trader) if self.player().pos.is_adjacent(st.pos) => {
                        self.talk(trader, events)
                    }
                    StructureKind::Dweller(_) if self.player().pos.is_adjacent(st.pos) => {
                        self.talk_below(s, events)
                    }
                    StructureKind::Sought(_) => self.talk_to_boy(events),
                    StructureKind::Home(_) if self.home_talks(s).is_some() => {
                        self.talk_at_home(events)
                    }
                    StructureKind::DeepSeal if self.slab_talks(s) => {
                        events.push(Event::Dialogue(crate::dialogue::Topic::Below(
                            crate::talk::Who::Wyrm,
                        )));
                        cost::FREE
                    }
                    StructureKind::OldHand(n) if self.player().pos.is_adjacent(st.pos) => {
                        self.talk_old_hand(n as usize, events)
                    }
                    _ => {
                        events.push(Event::Message("There is nobody there to talk to.".into()));
                        cost::FREE
                    }
                }
            }
            (InteractionTarget::Structure(s), Interaction::Travel) => {
                let st = self.structure(s);
                if !st.gone
                    && st.kind == StructureKind::Signpost
                    && self.player().pos.is_adjacent(st.pos)
                {
                    self.travel(events)
                } else {
                    events.push(Event::Message("The trail begins at the signpost.".into()));
                    cost::FREE
                }
            }
            (InteractionTarget::Structure(s), Interaction::Examine) => {
                if self.structure(s).hidden {
                    events.push(Event::Blocked);
                } else if self.is_wall_stone(s) {
                    let words = &crate::text::text().secrets;
                    let note = match self.structure(s).state {
                        OpenState::Closed => &words.examine_stone,
                        OpenState::Open => &words.examine_hollow,
                    };
                    events.push(Event::Message(note.clone()));
                } else if let Some(note) = self.oil_lever_told(s) {
                    events.push(Event::Message(note.into()));
                } else if let Some(note) = self.camp_fitting(self.structure(s).pos) {
                    events.push(Event::Message(note));
                } else if !self.read_testament(s, events) {
                    let kind = self.structure(s).kind;
                    let board = match kind {
                        StructureKind::DiggersTip(n) => Some(self.tip(n)),
                        _ => None,
                    };
                    let bed = self.bed_note(s).map(str::to_string);
                    let mut text = match bed.or_else(|| self.tomb_note(s)) {
                        Some(note) => note,
                        None => match self.patron_examine() {
                            Some(face)
                                if kind == StructureKind::CampFolk(crate::camp::Trader::Patron) =>
                            {
                                face
                            }
                            _ if kind == StructureKind::DeepSeal
                                && self.structure(s).state == crate::entity::OpenState::Open =>
                            {
                                crate::depths::words().seal_open_examine.clone()
                            }
                            // A board reads the same whether hints are on.
                            _ if board.is_some() => board.unwrap_or_default().to_string(),
                            _ if matches!(kind, StructureKind::Raised(_)) => {
                                self.raised_look(s).map_or("", |(_, look)| look).to_string()
                            }
                            _ => kind.description().to_string(),
                        },
                    };
                    if let Some(note) = self.puzzle_note(s) {
                        text = format!("{text} {note}");
                    }
                    events.push(Event::Message(text));
                    if let Some(note) = self.burial_note(s) {
                        events.push(Event::Message(note));
                    }
                    events.extend(self.bones_note(s).map(Event::Message));
                }
                cost::FREE
            }
            (InteractionTarget::Item(i), Interaction::Examine) => {
                if matches!(self.item(i).location, ItemLocation::Container(c) if !self.storage_in_reach(c))
                {
                    events.push(Event::Blocked);
                    return cost::FREE;
                }
                events.push(Event::Message(format!(
                    "You see: {}.",
                    self.item(i).display_name()
                )));
                if let Some((_, text)) = self.item(i).body_words() {
                    events.push(Event::Message(text.clone()));
                } else if let Some(parts) = self
                    .item(i)
                    .vessel_words()
                    .or_else(|| self.item(i).craft_words())
                {
                    // What this one looks like, and not what its like do.
                    events.extend(parts.into_iter().map(Event::Message));
                } else if let Some(text) = crate::codex::examine_item(self.item(i).kind) {
                    events.push(Event::Message(text.to_string()));
                }
                let history = self
                    .item(i)
                    .piece
                    .as_deref()
                    .and_then(crate::tomb::piece_text);
                if let Some(p) = history {
                    events.push(Event::Message(p.history.clone()));
                }
                events.extend(self.item(i).dead_look().map(Event::Message));
                if let Some(cut) = self.item(i).piece_words() {
                    events.push(Event::Message(cut.to_string()));
                }
                cost::FREE
            }
            (InteractionTarget::Actor(a), Interaction::Examine) => {
                events.push(Event::Message(self.actor(a).kind.description().to_string()));
                events.extend(self.lord_known(a).map(Event::Message));
                events.extend(self.hand_known(a).map(Event::Message));
                events.extend(self.wounds_told(a).map(Event::Message));
                let fed = self.barrow_dead_told(a);
                events.extend(fed.map(|f| Event::Message(f.into())));
                self.page_examined(a, events);
                cost::FREE
            }
            (InteractionTarget::Structure(s), Interaction::Open)
                if self.structure(s).kind == StructureKind::Sarcophagus
                    && self.structure(s).state == OpenState::Closed =>
            {
                // A stone lid is not lifted, it is worked off.
                self.start_task(s, Job::PryLid, events)
            }
            (InteractionTarget::Structure(s), Interaction::Open)
                if self.structure(s).kind == StructureKind::Coffin =>
            {
                self.pry_coffin(s, events)
            }
            (InteractionTarget::Trap(t), Interaction::Examine) => {
                if let Some(trap) = self.traps.get(t as usize) {
                    let state = if trap.disarmed {
                        " It has been made safe."
                    } else if trap.sprung {
                        " It has gone off."
                    } else {
                        ""
                    };
                    events.push(Event::Message(format!("{}{state}", trap.kind.tell())));
                }
                cost::FREE
            }
            (InteractionTarget::Trap(t), Interaction::Disarm) => self.disarm(t as usize, events),
            (InteractionTarget::Trap(t), Interaction::Reset) => self.reset_trap(t as usize, events),
            (InteractionTarget::Trap(t), Interaction::Salvage) => self.salvage(t as usize, events),
            (InteractionTarget::Structure(s), Interaction::Pull) => self.pull_slab_lever(s, events),
            (InteractionTarget::Structure(s), Interaction::LayOut) => self.lay_out(s, events),
            (InteractionTarget::Structure(s), Interaction::CopyName) => self.copy_name(s, events),
            (InteractionTarget::Structure(s), Interaction::Unlock) => self.unlock(s, events),
            (InteractionTarget::Structure(s), Interaction::Spike) => self.spike_door(s, events),
            (InteractionTarget::Structure(s), Interaction::Lift)
                if self.structure(s).kind == StructureKind::Phylactery =>
            {
                self.lift_vessel(s, events)
            }
            (InteractionTarget::Structure(s), Interaction::Lift) => self.lift_urn(s, events),
            (InteractionTarget::Structure(s), Interaction::Smash)
                if self.structure(s).kind == StructureKind::Phylactery =>
            {
                self.break_vessel(s, events)
            }
            (InteractionTarget::Structure(s), Interaction::Smash) => self.smash_urn(s, events),
            (InteractionTarget::Structure(s), Interaction::BurnMold) => {
                let at = self.structure(s).pos;
                self.burn_mold(at, events)
            }
            (InteractionTarget::Structure(s), Interaction::Rummage) => self.rummage(s, events),
            (InteractionTarget::Structure(s), Interaction::Read) => self.read_stone(s, events),
            (InteractionTarget::Structure(s), Interaction::Work(job)) => {
                self.start_task(s, job, events)
            }
            (InteractionTarget::Structure(s), Interaction::TieRope) => self.tie_rope(s, events),
            (InteractionTarget::Structure(s), Interaction::ThrowGrapnel) => {
                self.throw_grapnel(s, events)
            }
            (InteractionTarget::Structure(s), Interaction::FreeClimb) => self.free_climb(s, events),
            (InteractionTarget::Structure(s), Interaction::Untie) => self.untie_rope(s, events),
            (InteractionTarget::Structure(s), Interaction::Climb) => self.climb(s, events),
            (InteractionTarget::Structure(s), Interaction::Open | Interaction::Close) => {
                let was = self.structure(s).state;
                let (new, done) = self.set_open(s, interaction);
                events.extend(new);
                if !done {
                    return cost::FREE;
                }
                let st = self.structure(s);
                let (kind, at, moved) = (st.kind, st.pos, st.state != was);
                let opened = st.state == OpenState::Open;
                let sound = match (kind, moved, opened) {
                    (_, false, _) => Sound::DoorStuck,
                    (StructureKind::Door, _, true) => Sound::DoorOpen,
                    (StructureKind::Door, _, false) => Sound::DoorClose,
                    (StructureKind::Sarcophagus, _, _) => Sound::StoneLid,
                    (_, _, true) => Sound::LidOpen,
                    (_, _, false) => Sound::LidClose,
                };
                self.make_noise(at, loud::DOOR, sound, ActorId::PLAYER, true, events);
                // Lifting the lid of a tomb is touching the goods of the dead.
                if moved && opened {
                    self.spring_attached(s, events);
                }
                if moved && opened && kind != StructureKind::Door {
                    if kind.is_burial() {
                        self.unseal(s, events, true);
                    }
                    self.disturb(at, events);
                }
                cost::OPEN_CLOSE
            }
            (InteractionTarget::Structure(s), Interaction::Break) => self.break_open(s, events),
            (InteractionTarget::Item(i), Interaction::Take) => {
                let at = self.item_pos(i);
                let from = self.item(i).location;
                let (event, done) = self.take(i);
                events.push(event);
                if done {
                    self.handled(at, Sound::ItemTake, events);
                    self.goods_cue(i, false, events);
                    self.oddment_moved(i, from, events);
                    self.artifact_moved(i, from, events);
                    self.study(i, events);
                    if crate::oddments::is_organ_jar(self.item(i).kind) {
                        events.push(Event::Message(
                            "Something in the jar shifts and rattles as you lift it. Carried with care it will keep."
                                .into(),
                        ));
                    }
                    cost::TAKE
                } else {
                    cost::FREE
                }
            }
            (InteractionTarget::Structure(s), Interaction::Force) => self.force_door(s, events),
            (InteractionTarget::Actor(a), Interaction::Attack(blow)) => {
                self.player_attack(a, blow, events)
            }
            (InteractionTarget::Actor(a), Interaction::Shove) => self.player_shove(a, events),
            (InteractionTarget::Structure(s), Interaction::Puzzle(act)) => {
                self.puzzle_act(s, act, events)
            }
            (InteractionTarget::Structure(s), Interaction::Bed(act)) => {
                self.work_bed(s, act, events)
            }
            (InteractionTarget::Structure(s), Interaction::Reforge) => self.reforge(s, events),
            (InteractionTarget::Structure(s), Interaction::Below(act)) => {
                self.below_act(s, act, events)
            }
            (InteractionTarget::Structure(s), Interaction::Pick) => self.pick_plant(s, events),
            (InteractionTarget::Structure(s), Interaction::Spot(act)) => {
                self.spot_act(s, act, events)
            }
            (InteractionTarget::Structure(s), Interaction::Landmark(act)) => {
                self.landmark_act(s, act, events)
            }
            (InteractionTarget::Structure(s), Interaction::GatherBones) => {
                self.gather_bones(s, events)
            }
            (InteractionTarget::Structure(s), Interaction::SearchFallen) => {
                if matches!(self.structure(s).kind, StructureKind::Sought(_)) {
                    self.search_sought(s, events)
                } else {
                    self.search_fallen(s, events)
                }
            }
            (InteractionTarget::Structure(s), Interaction::Butcher) => self.butcher(s, events),
            (InteractionTarget::Structure(s), Interaction::Tomb(act)) => {
                self.tomb_act(s, act, events)
            }
            (InteractionTarget::Actor(a), Interaction::TakeMask) => self.take_mask(a, events),
            (InteractionTarget::Actor(a), Interaction::Question) => self.question(a, events),
            (InteractionTarget::Actor(_), Interaction::Carry) => self.carry_princess(events),
            (InteractionTarget::Actor(_), Interaction::Bargain(act)) => self.withstand(act, events),
            (InteractionTarget::Actor(_), Interaction::SetDown) => self.set_princess_down(events),
            (InteractionTarget::Actor(a), Interaction::SpeakName) => self.speak_name(a, events),
            (InteractionTarget::Actor(a), Interaction::Parley) => self.hail_dead(a, events),
            (InteractionTarget::Item(i), Interaction::Light) => self.light_item(i, events),
            (InteractionTarget::Structure(s), Interaction::Light) => self.light_brazier(s, events),
            (InteractionTarget::Structure(s), Interaction::Snuff) => self.snuff_brazier(s, events),
            (InteractionTarget::Item(i), Interaction::Snuff) => {
                if self.item(i).lit && self.item_in_reach(i) {
                    let here = self.player().pos;
                    self.make_noise(here, 0, Sound::FlameOut, ActorId::PLAYER, false, events);
                    self.items[i.0 as usize].lit = false;
                    events.push(Event::Message(format!(
                        "You put out the {}.",
                        self.item(i).kind.name()
                    )));
                }
                cost::FREE
            }
            (InteractionTarget::Item(i), Interaction::Refill) => self.refill_item(i, events),
            (InteractionTarget::ItemsAt(pos), Interaction::TakeAll) => {
                let items: Vec<ItemId> = self.levels[pos.level]
                    .cell(pos.x, pos.y)
                    .map(|c| c.items.iter().rev().copied().collect())
                    .unwrap_or_default();
                let mut spent = cost::FREE;
                for i in items {
                    // Grabbing by the armful breaks what is breakable.
                    if self.fumbles(i, events) {
                        spent += cost::TAKE;
                        continue;
                    }
                    let (event, done) = self.take(i);
                    events.push(event);
                    if done {
                        spent += cost::TAKE;
                        self.study(i, events);
                    }
                }
                if spent > 0 {
                    self.handled(Some(pos), Sound::ItemTake, events);
                }
                spent
            }
            _ => cost::FREE,
        }
    }

    /// True if the player can lay hands on a storage: their own pack, a
    /// container inside something they can reach, or an open structure
    /// next to them.
    pub fn storage_in_reach(&self, id: ContainerId) -> bool {
        if id == self.belt || self.pack_in_reach(id) {
            return true;
        }
        if let Some((s, st)) = self.structures().find(|(_, s)| s.container == Some(id)) {
            let open = st.state == OpenState::Open
                || (st.kind.is_surface()
                    && st.kind != StructureKind::Niche
                    && !self.is_wall_stone(s));
            return open
                && !st.hidden
                && !st.gone
                && self.player().pos.is_adjacent(st.pos)
                && self.camp_edge(self.player().pos, st.pos)
                && !self.covered(st.pos);
        }
        self.items
            .iter()
            .position(|i| i.container == Some(id))
            .is_some_and(|i| self.item_in_reach(ItemId(i as u32)))
    }

    /// Every storage the looter could look into from where they stand:
    /// what stands open or lies on a table beside them, nearest first,
    /// then the packs of
    /// hired hands at their elbow.
    pub fn storages_in_reach(&self) -> Vec<ContainerId> {
        let here = self.player().pos;
        let mut open: Vec<(u32, ContainerId)> = self
            .structures
            .iter()
            .filter(|s| s.pos.level == here.level)
            .filter_map(|s| Some((s.pos.distance(here), s.container?)))
            .filter(|(_, c)| self.storage_in_reach(*c))
            .collect();
        open.sort_by_key(|(d, _)| *d);
        let mut out: Vec<ContainerId> = open.into_iter().map(|(_, c)| c).collect();
        out.extend(
            self.hire
                .hands
                .iter()
                .filter_map(|h| h.pack)
                .chain(self.beasts().iter().map(|b| b.bags))
                .filter(|c| self.pack_in_reach(*c)),
        );
        out
    }

    /// True if the player can lay hands on an item where it is now.
    pub fn item_in_reach(&self, id: ItemId) -> bool {
        match self.item(id).location {
            ItemLocation::Ground(pos) => {
                self.player().pos.is_adjacent(pos)
                    && self.camp_edge(self.player().pos, pos)
                    && !self.covered(pos)
            }
            ItemLocation::Equipped(_) => true,
            ItemLocation::Container(c) => self.storage_in_reach(c),
            ItemLocation::Gone => false,
        }
    }

    /// One attempt to force a stuck door: Might against Standard, five
    /// turns and a point of stamina whether it gives or not.
    fn force_door(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        if st.kind != StructureKind::Door || st.stuck == Stuck::No {
            return fail("It is not stuck.");
        }
        if !self.player().pos.is_adjacent(st.pos) {
            return fail("You can't reach that.");
        }
        if self.player().stamina <= 0 {
            return fail("You are too spent to try. Rest first.");
        }
        let character = self.player().character.clone();
        let modifiers = self.force_modifiers();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Might,
            Difficulty::Standard,
            modifiers,
        );
        self.player_mut().stamina -= 1;
        events.push(Event::Check(result.clone()));
        let at = self.structure(id).pos;
        let sound = if result.success {
            Sound::DoorBurst
        } else {
            Sound::DoorStuck
        };
        self.make_noise(at, loud::FORCE, sound, ActorId::PLAYER, true, events);
        self.force_outcome(id, &result, events)
    }

    /// What a roll to force a door comes to. Also used when the roll is
    /// pushed.
    pub(crate) fn force_outcome(
        &mut self,
        id: StructureId,
        result: &check::CheckResult,
        events: &mut Vec<Event>,
    ) -> u32 {
        let name = self.structure(id).kind.name();
        let st = &mut self.structures[id.0 as usize];
        if result.success {
            st.stuck = Stuck::No;
            st.state = OpenState::Open;
            let at = st.pos;
            self.cairn_damage(at, events);
            events.push(Event::Message(format!(
                "The {name} shudders, gives, and grinds open."
            )));
            // A critical has it open in half the time.
            if result.critical {
                self.paced(cost::FORCE_DOOR) / 2
            } else {
                self.paced(cost::FORCE_DOOR)
            }
        } else {
            st.stuck = Stuck::Known;
            events.push(Event::Message(format!("The {name} holds.")));
            if result.fumble {
                let player = self.player_mut();
                player.stamina = (player.stamina - 2).max(0);
                events.push(Event::Message(
                    "You wrench your shoulder against it and lose your wind.".into(),
                ));
            } else {
                self.pending = Some(Pending::Force {
                    door: id,
                    result: result.clone(),
                });
            }
            self.paced(cost::FORCE_DOOR)
        }
    }

    /// Sets a torch or lamp burning. One from the pack goes into a free
    /// hand first; one lying on the ground burns where it lies.
    fn light_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let name = self.item(id).kind.name();
        let mut fail = |text: String| {
            events.push(Event::Message(text));
            cost::FREE
        };
        if !self.item_in_reach(id) {
            return fail("You can't reach that.".into());
        }
        if self.light_interaction(id) != Some(Interaction::Light) {
            return fail(format!("The {name} will not light."));
        }
        if let ItemLocation::Container(_) = self.item(id).location {
            let free = [EquipSlot::OffHand, EquipSlot::MainHand]
                .into_iter()
                .find(|s| self.player().equipment[s.index()].is_none());
            let Some(slot) = free else {
                return fail(format!("You need a free hand to hold the {name}."));
            };
            self.equip(id, slot);
        }
        // A flame already in reach saves the fumbling with flint.
        let from_flame = self
            .light_sources()
            .iter()
            .any(|(_, pos)| self.player().pos.is_adjacent(*pos));
        self.items[id.0 as usize].lit = true;
        let here = self.player().pos;
        self.make_noise(
            here,
            loud::HANDLE,
            Sound::FlameLit,
            ActorId::PLAYER,
            true,
            events,
        );
        let fuel = self.item(id).fuel;
        events.push(Event::Message(if from_flame {
            format!("You light the {name} from the flame. It will burn for {fuel} turns.")
        } else {
            format!("You strike sparks until the {name} catches. It will burn for {fuel} turns.")
        }));
        if from_flame {
            cost::LIGHT_FLAME
        } else {
            cost::LIGHT_FLINT
        }
    }

    /// Sets a cold brazier burning, from a flame in reach or with flint.
    /// It burns on until somebody puts it out.
    fn light_brazier(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        if st.kind != StructureKind::Brazier
            || st.gone
            || st.state == OpenState::Open
            || !self.player().pos.is_adjacent(st.pos)
        {
            events.push(Event::Message("You can't light that from here.".into()));
            return cost::FREE;
        }
        let at = st.pos;
        let from_flame = self
            .light_sources()
            .iter()
            .any(|(_, pos)| self.player().pos.is_adjacent(*pos) || *pos == self.player().pos);
        self.structures[id.0 as usize].state = OpenState::Open;
        self.make_noise(
            at,
            loud::HANDLE,
            Sound::FlameLit,
            ActorId::PLAYER,
            true,
            events,
        );
        events.push(Event::Message(if from_flame {
            "You hold your flame to the old coals until they catch.".into()
        } else {
            "You strike sparks into the old coals until they catch.".into()
        }));
        self.brazier_kindled(id, events);
        if from_flame {
            cost::LIGHT_FLAME
        } else {
            cost::LIGHT_FLINT
        }
    }

    /// Smothers a burning brazier.
    fn snuff_brazier(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        if st.kind != StructureKind::Brazier
            || st.state != OpenState::Open
            || !self.player().pos.is_adjacent(st.pos)
        {
            return cost::FREE;
        }
        let at = st.pos;
        self.structures[id.0 as usize].state = OpenState::Closed;
        self.make_noise(at, 0, Sound::FlameOut, ActorId::PLAYER, false, events);
        events.push(Event::Message(
            "You turn the coals over with your blade until the brazier is dark.".into(),
        ));
        self.brazier_snuffed(id, events);
        cost::LIGHT_FLAME
    }

    /// Fills an empty lamp from a flask of oil in the pack.
    fn refill_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let kind = self.item(id).kind;
        if !self.item_in_reach(id) || self.light_interaction(id) != Some(Interaction::Refill) {
            events.push(Event::Message("You have nothing to fill it with.".into()));
            return cost::FREE;
        }
        let Some(flask) = self.oil_at_hand() else {
            return cost::FREE;
        };
        self.destroy_item(flask);
        let here = self.player().pos;
        self.make_noise(
            here,
            loud::HANDLE,
            Sound::LampFill,
            ActorId::PLAYER,
            true,
            events,
        );
        self.items[id.0 as usize].fuel = kind.burn_turns();
        self.items[id.0 as usize].bright = false;
        events.push(Event::Message(format!(
            "You empty a flask of oil into the {}.",
            kind.name()
        )));
        cost::REFILL
    }

    pub(crate) fn player_move_item(
        &mut self,
        item: ItemId,
        dest: ItemDest,
        events: &mut Vec<Event>,
    ) -> u32 {
        let name = self.item(item).display_name();
        // Digging in the pack with something at your throat takes twice
        // as long.
        let mut rummage = if self.adjacent_enemies().is_empty() {
            cost::MOVE_ITEM
        } else {
            cost::MOVE_ITEM_IN_A_FIGHT
        };
        // What hangs at the belt comes to hand as part of using it,
        // once a turn.
        let from_belt = self.item(item).location == ItemLocation::Container(self.belt);
        let to_belt = matches!(dest, ItemDest::Container(c, _) if c == self.belt);
        if from_belt && !to_belt {
            let turn = self.turn();
            rummage = if self.belt_drawn == Some(turn) {
                cost::MOVE_ITEM
            } else {
                cost::FREE
            };
            self.belt_drawn = Some(turn);
        }
        if !self.item_in_reach(item) {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        if self.item(item).kind == crate::entity::ItemKind::BurialCup {
            events.push(Event::Message(crate::elven::line("full").into()));
            return cost::FREE;
        }
        let from = self.item(item).location;
        let from_pos = self.item_pos(item);
        let spent = self.place_item(item, dest, from, rummage, &name, events);
        // A plinth that weighs what it holds does not wait for the
        // clock: setting a thing down can cost no time at all.
        if self.item(item).location != from {
            self.puzzle_turn(0, events);
        }
        // Out of a tomb and into the hand is the first good look at it.
        if self.item(item).location != from
            && matches!(from, ItemLocation::Container(c) if !self.carried_storages().contains(&c))
        {
            self.study(item, events);
        }
        if spent > 0
            || (dest == ItemDest::Ground && from != ItemLocation::Ground(self.player().pos))
        {
            let sound = if dest == ItemDest::Ground {
                Sound::ItemDrop
            } else {
                Sound::ItemTake
            };
            // Only what comes out of a tomb's own goods wakes its owner.
            let tomb = matches!(from, ItemLocation::Container(c)
                if self.structures.iter().any(|s| s.container == Some(c)));
            let at = from_pos.filter(|_| tomb || matches!(from, ItemLocation::Ground(_)));
            self.handled(at, sound, events);
            self.goods_cue(item, dest == ItemDest::Ground, events);
        }
        self.oddment_moved(item, from, events);
        self.artifact_moved(item, from, events);
        spent
    }

    fn place_item(
        &mut self,
        item: ItemId,
        dest: ItemDest,
        from: ItemLocation,
        rummage: u32,
        name: &str,
        events: &mut Vec<Event>,
    ) -> u32 {
        match dest {
            ItemDest::Container(c, at) => {
                if !self.storage_in_reach(c) {
                    events.push(Event::Message("You can't reach that.".into()));
                    return cost::FREE;
                }
                if self.pack_refuses(c, item, events) {
                    return cost::FREE;
                }
                if !self.move_to_container(item, c, at) {
                    events.push(Event::Message(format!("The {name} does not fit there.")));
                    return cost::FREE;
                }
                // Shuffling things about inside one storage is free.
                if from == ItemLocation::Container(c) {
                    cost::FREE
                } else {
                    rummage
                }
            }
            ItemDest::Equip(slot) => {
                if from == ItemLocation::Equipped(slot) {
                    return cost::FREE;
                }
                if !self.item(item).kind.equip_slots().contains(&slot) {
                    events.push(Event::Message(format!("The {name} can't go there.")));
                    return cost::FREE;
                }
                // What is there already changes places with it: back to
                // where the new thing came from, else into the pack, else
                // to the looter's feet.
                if let Some(old) = self.player().equipment[slot.index()] {
                    let old_name = self.item(old).display_name();
                    self.drop_item(old);
                    if !self.equip(item, slot) {
                        self.equip(old, slot);
                        events.push(Event::Message(format!("The {name} can't go there.")));
                        return cost::FREE;
                    }
                    let mut homes: Vec<ContainerId> = Vec::new();
                    if let ItemLocation::Container(c) = from {
                        homes.push(c);
                    }
                    homes.extend(self.player_bag());
                    let back_in_hand = match from {
                        ItemLocation::Equipped(other) => self.equip(old, other),
                        _ => false,
                    };
                    let stowed = back_in_hand
                        || homes.into_iter().any(|c| {
                            self.item(old).container != Some(c)
                                && !self.pack_refuses(c, old, &mut Vec::new())
                                && self.move_to_container(old, c, None)
                        });
                    events.push(Event::Message(if stowed {
                        format!("You put the {old_name} away and take the {name}.")
                    } else {
                        format!(
                            "You take the {name}. There is no room for the {old_name}: it lies at your feet."
                        )
                    }));
                } else if !self.equip(item, slot) {
                    events.push(Event::Message(format!("The {name} can't go there.")));
                    return cost::FREE;
                }
                // From hand to hand is quick; out of the pack is not.
                if matches!(from, ItemLocation::Container(_)) {
                    rummage
                } else {
                    cost::MOVE_ITEM
                }
            }
            ItemDest::Ground if self.item(item).kind == crate::entity::ItemKind::Urn => {
                self.drop_urn(item, events);
                cost::FREE
            }
            ItemDest::Ground => {
                self.drop_item(item);
                events.push(Event::Message(format!("You drop the {name}.")));
                // A pack let fall is heard.
                if self.item(item).container.is_some() {
                    let here = self.player().pos;
                    self.make_noise(
                        here,
                        loud::DRAG,
                        Sound::ItemDrop,
                        ActorId::PLAYER,
                        true,
                        events,
                    );
                }
                // Letting go of something is free, as in a fight it must be.
                cost::FREE
            }
        }
    }

    /// Charges the player `spent` hundredths of a turn and runs every other
    /// actor that is due before the player may act again.
    pub(crate) fn pass_time(&mut self, spent: u32, events: &mut Vec<Event>) {
        self.topple(events);
        let before = self.time;
        self.start_recovery();
        let fuel_before = self.carried_light().map(|i| (i, self.item(i).fuel));
        let speed = self.player().speed() * self.quickness() / 100;
        self.player_mut().next_time += schedule::ticks(spent, speed);
        self.refresh_zone();
        while let Some(id) = schedule::next_actor(&self.actors) {
            if id == ActorId::PLAYER || self.over.is_some() {
                break;
            }
            self.time = self.actor(id).next_time;
            self.recover_wounds(events);
            let from = self.actor(id).pos;
            let spent = self.creature_turn(id, events);
            let spent = self.limping(id, from, spent);
            let actor = &mut self.actors[id.0 as usize];
            actor.next_time += schedule::ticks(spent, actor.speed());
        }
        if self.over.is_some() {
            return;
        }
        self.time = self.player().next_time;
        self.recover_wounds(events);

        for item in self.burn(before, self.time) {
            let name = self.item(item).kind.name();
            let seen = self.item_in_reach(item);
            if self.carried_items().contains(&item) {
                self.light_failed = true;
            }
            if self.item(item).kind.burns_away() {
                self.destroy_item(item);
                if seen {
                    events.push(Event::Message(format!(
                        "Your {name} gutters and burns out."
                    )));
                }
            } else if seen {
                events.push(Event::Message(format!("The {name} runs dry and goes out.")));
            }
        }
        if let Some((item, was)) = fuel_before {
            let now = self.item(item).fuel;
            for mark in crate::light::FUEL_WARNINGS {
                if self.item(item).lit && was > mark && now <= mark {
                    events.push(Event::Message(format!(
                        "Your {} is burning low: {now} turns left.",
                        self.item(item).kind.name()
                    )));
                }
            }
        }
        let left = crate::light::daylight_left(self.turn());
        let was = crate::light::daylight_left(before / schedule::TURN);
        let dusk = crate::light::DUSK_TURNS;
        if was > dusk && left <= dusk {
            events.push(Event::Message("The sun is low. Dusk is coming on.".into()));
        } else if was > 0 && left == 0 {
            events.push(Event::Message("Night falls over the barrows.".into()));
        } else if was == 0 && left > 0 {
            events.push(Event::Message("The sun comes up.".into()));
        }
        let turns = (self.turn() - before / schedule::TURN) as u32;
        let dawns = (was == 0 && left > 0) as u32;
        self.suffer(turns, dawns, events);
        self.sorcery_turn(events);
        self.rituals_turn(events);
        self.arcane_turn(events);
        self.necro_turn(events);
        self.blood_turn(turns, events);
        self.bleed_turn(turns, events);
        self.brew_turn(turns, events);
        self.potion_turn(turns, events);
        self.liquid_turn(events);
        self.puzzle_turn(turns, events);
        self.tomb_turn(events);
        self.provisions_turn(events);
        self.lore_turn(events);
        self.flood_turn(turns, events);
        self.engines_turn(turns, events);
        self.topple(events);
        self.breathe(turns, events);
        self.raise_alarm(turns, events);
        self.cairn_turn(turns, events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actor::ActorKind;
    use crate::entity::ItemKind;
    use crate::schedule::TURN;

    fn demo() -> World {
        World::new_demo(77)
    }

    fn rats(w: &World) -> Vec<(ActorId, GridPos)> {
        w.actors()
            .filter(|(_, a)| a.kind == ActorKind::RatPack)
            .map(|(id, a)| (id, a.pos))
            .collect()
    }

    #[test]
    fn a_stair_underfoot_is_taken_where_the_looter_stands() {
        use crate::background::Background;
        use crate::tile::Tile;
        let mut w = World::from_rows(&["#####", "#...#", "#####"], Background::Knight, 3);
        // Nothing to take on plain floor.
        let before = w.player().pos;
        w.perform(Action::TakeStair);
        assert_eq!(w.player().pos, before);
        assert_eq!(w.time(), 0);
        // A stair up under the looter's feet.
        w.levels[before.level].set_tile(before.x, before.y, Tile::StairsUp);
        let events = w.perform(Action::TakeStair);
        assert_eq!(
            w.player().pos,
            GridPos::new(before.level - 1, before.x, before.y)
        );
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::LevelChanged { down: false })));
        assert!(w.time() > 0);
    }

    #[test]
    fn a_stair_one_step_off_is_walked_onto_and_taken_if_it_is_the_only_one() {
        use crate::background::Background;
        use crate::tile::Tile;
        let rows = &["#####", "#.@.#", "#####"];
        let mut w = World::from_rows(rows, Background::Knight, 3);
        let here = w.player().pos;
        w.levels[here.level].set_tile(here.x + 1, here.y, Tile::StairsUp);
        w.refresh_sight();
        assert_eq!(w.stair_beside(), Some(Dir8::E));
        let mut two = World::from_rows(rows, Background::Knight, 3);
        for dx in [-1, 1] {
            two.levels[here.level].set_tile(here.x + dx, here.y, Tile::StairsUp);
        }
        two.refresh_sight();
        assert_eq!(two.stair_beside(), None, "which of them is not said");
        w.perform(Action::TakeStair);
        assert_ne!(w.player().pos, here);
    }

    #[test]
    fn a_thing_put_where_another_is_worn_changes_places_with_it() {
        use crate::action::ItemDest;
        use crate::background::Background;
        let mut w = World::from_rows(&["#####", "#...#", "#####"], Background::Knight, 3);
        let slot = EquipSlot::MainHand;
        let old = w.player().equipment[slot.index()].expect("a knight has a weapon in hand");
        let bag = w.player_bag().expect("a knight has a bag");
        let dagger = w
            .spawn_item(ItemKind::Dagger, ItemLocation::Container(bag))
            .expect("room for a dagger");
        w.perform(Action::MoveItem(dagger, ItemDest::Equip(slot)));
        assert_eq!(w.player().equipment[slot.index()], Some(dagger));
        assert_eq!(w.item(old).location, ItemLocation::Container(bag));
        // And from the ground, with the old one going into the bag.
        let here = w.player().pos;
        let club = w
            .spawn_item(ItemKind::Dagger, ItemLocation::Ground(here))
            .unwrap();
        w.perform(Action::MoveItem(club, ItemDest::Equip(slot)));
        assert_eq!(w.player().equipment[slot.index()], Some(club));
        assert_eq!(w.item(dagger).location, ItemLocation::Container(bag));
        // What cannot be worn there leaves everything as it was.
        let bandage = w
            .spawn_item(ItemKind::Bandage, ItemLocation::Container(bag))
            .unwrap();
        w.perform(Action::MoveItem(bandage, ItemDest::Equip(slot)));
        assert_eq!(w.player().equipment[slot.index()], Some(club));
    }

    #[test]
    fn the_first_wounding_blow_on_a_downed_looter_is_the_last() {
        use crate::background::Background;
        use crate::wound::Location;
        let mut w = World::from_rows(&["#####", "#...#", "#####"], Background::Thief, 3);
        w.player_mut().health.dying = Some(8);
        let mut events = Vec::new();
        // A blow the armour turns changes nothing.
        w.hurt_player(0, Location::Body, ActorKind::RatPack, &mut events);
        assert!(w.death().is_none());
        w.hurt_player(30, Location::Body, ActorKind::Shambler, &mut events);
        let death = w.death().expect("the blow ends it");
        assert!(death.cause.starts_with("Finished where they lay"));
        let mortal = events
            .iter()
            .filter(|e| matches!(e, Event::Message(m) if m.contains("mortal wound")))
            .count();
        assert_eq!(mortal, 0);
    }

    #[test]
    fn the_demo_has_rats_on_both_levels() {
        let w = demo();
        let levels: Vec<usize> = rats(&w).iter().map(|(_, p)| p.level).collect();
        assert_eq!(levels, vec![0, 1, 1]);
    }

    #[test]
    fn time_only_passes_when_the_player_acts() {
        let mut w = demo();
        let before = rats(&w);
        assert_eq!(w.time(), 0);
        // Looking at things and walking into walls costs nothing.
        w.perform(Action::Interact(
            InteractionTarget::Actor(before[0].0),
            Interaction::Examine,
        ));
        w.player_mut().pos = GridPos::new(0, 0, 0);
        assert_eq!(w.perform(Action::Move(Dir8::W)), vec![Event::Blocked]);
        assert_eq!(w.time(), 0);
        assert_eq!(rats(&w), before);

        w.perform(Action::Wait);
        assert_eq!(w.time(), TURN);
        assert_eq!(w.turn(), 1);
    }

    #[test]
    fn rats_wander_while_the_player_waits() {
        let mut w = demo();
        let before = rats(&w);
        let mut moves = 0;
        for _ in 0..40 {
            for e in w.perform(Action::Wait) {
                if let Event::ActorMoved { actor, from, to } = e {
                    assert_ne!(actor, ActorId::PLAYER);
                    assert!(from.is_adjacent(to));
                    assert!(w.is_passable(to));
                    moves += 1;
                }
            }
        }
        // The pack on the looter's level wanders. Those below are
        // outside the simulation zone and wait for someone to come down.
        assert!(moves >= 30, "the rats moved only {moves} times in 40 turns");
        assert_ne!(rats(&w), before);
        // They never leave their level.
        let levels: Vec<usize> = rats(&w).iter().map(|(_, p)| p.level).collect();
        assert_eq!(levels, vec![0, 1, 1]);
    }

    #[test]
    fn a_rat_is_faster_than_a_looter() {
        let mut w = demo();
        for _ in 0..40 {
            w.perform(Action::Wait);
        }
        // 40 turns at speed 125 is 50 rat actions, the last one due at or
        // after the player's time.
        let (rat, _) = rats(&w)[0];
        assert_eq!(w.time(), 40 * TURN);
        assert!(w.actor(rat).next_time >= w.time());
        assert!(w.actor(rat).next_time < w.time() + TURN);
    }

    #[test]
    fn actors_do_not_share_a_cell() {
        let mut w = demo();
        let (_, pos) = rats(&w)[0];
        w.player_mut().pos = pos.offset(-1, 0);
        assert!(w.spawn_actor(ActorKind::RatPack, pos).is_none());
        // Walking into a creature strikes at it and takes a turn.
        let events = w.perform(Action::Move(Dir8::E));
        assert!(matches!(events[0], Event::Attack(_)));
        assert_eq!(w.time(), TURN);
        assert_eq!(w.player().pos, pos.offset(-1, 0));

        for _ in 0..200 {
            w.perform(Action::Wait);
            let mut seen = std::collections::HashSet::new();
            for (_, a) in w.actors().filter(|(_, a)| a.alive) {
                assert!(seen.insert(a.pos), "two actors at {:?}", a.pos);
            }
        }
    }

    #[test]
    fn actions_have_turn_costs() {
        let mut w = demo();
        // A step.
        w.perform(Action::Move(Dir8::W));
        assert_eq!(w.time(), TURN);
        // Opening the chest at (4, 4), next to the player at (4, 5).
        let chest = w.levels[0].cell(4, 4).unwrap().structures[0];
        w.interact(InteractionTarget::Structure(chest), Interaction::Open);
        assert_eq!(w.time(), 2 * TURN);
        // Moving a sword from the chest to the pack, then to a free hand.
        let storage = w.structure(chest).container.unwrap();
        let sword = w
            .container(storage)
            .items()
            .iter()
            .map(|(i, _, _)| *i)
            .find(|i| w.item(*i).kind == ItemKind::Sword)
            .unwrap();
        let bag = w.player_bag().unwrap();
        w.perform(Action::MoveItem(sword, ItemDest::Container(bag, None)));
        assert_eq!(w.time(), 3 * TURN);
        // Rearranging inside the pack is free.
        w.perform(Action::MoveItem(
            sword,
            ItemDest::Container(bag, Some((4, 1))),
        ));
        assert_eq!(w.time(), 3 * TURN);
        w.perform(Action::MoveItem(sword, ItemDest::Equip(EquipSlot::OffHand)));
        assert_eq!(w.time(), 4 * TURN);
        // A slot that is taken: the two change places, from hand to
        // hand, for a turn.
        let held = w.player().equipment[EquipSlot::MainHand.index()];
        w.perform(Action::MoveItem(
            sword,
            ItemDest::Equip(EquipSlot::MainHand),
        ));
        assert_eq!(
            w.player().equipment[EquipSlot::MainHand.index()],
            Some(sword)
        );
        assert!(
            held.is_some_and(|h| w.item(h).location != ItemLocation::Equipped(EquipSlot::MainHand))
        );
        assert_eq!(w.time(), 5 * TURN);
        // Dropping is free.
        w.perform(Action::MoveItem(sword, ItemDest::Ground));
        assert_eq!(w.time(), 5 * TURN);
        assert_eq!(w.item(sword).location, ItemLocation::Ground(w.player().pos));
    }

    #[test]
    fn take_all_costs_a_turn_per_item() {
        let mut w = demo();
        let pos = GridPos::new(0, 6, 6);
        w.interact(InteractionTarget::ItemsAt(pos), Interaction::TakeAll);
        assert_eq!(w.time(), 4 * TURN);
    }

    #[test]
    fn items_out_of_reach_cannot_be_moved() {
        let mut w = demo();
        let chest = w.levels[0].cell(4, 4).unwrap().structures[0];
        let storage = w.structure(chest).container.unwrap();
        let inside = w.container(storage).items()[0].0;
        let bag = w.player_bag().unwrap();
        // The chest is closed.
        let events = w.perform(Action::MoveItem(inside, ItemDest::Container(bag, None)));
        assert_eq!(events, vec![Event::Message("You can't reach that.".into())]);
        assert_eq!(w.item(inside).location, ItemLocation::Container(storage));
        // Open it, walk away, and it is out of reach again.
        w.interact(InteractionTarget::Structure(chest), Interaction::Open);
        assert!(w.storage_in_reach(storage));
        w.player_mut().pos = GridPos::new(0, 20, 20);
        assert!(!w.item_in_reach(inside));
        // A sword far off on the ground.
        let far = *w.levels[0].cell(6, 6).unwrap().items.last().unwrap();
        w.perform(Action::MoveItem(far, ItemDest::Equip(EquipSlot::OffHand)));
        assert_eq!(
            w.item(far).location,
            ItemLocation::Ground(GridPos::new(0, 6, 6))
        );
        assert_eq!(w.time(), TURN);
    }

    /// A walk that uses every kind of action: down into the first barrow,
    /// through its door, and back out.
    fn script(w: &World) -> Vec<Action> {
        let chest = w.levels[0].cell(4, 4).unwrap().structures[0];
        let mut actions = vec![
            Action::Move(Dir8::W),
            Action::Interact(InteractionTarget::Structure(chest), Interaction::Open),
            Action::Interact(
                InteractionTarget::ItemsAt(GridPos::new(0, 5, 5)),
                Interaction::TakeAll,
            ),
            Action::Wait,
            Action::Move(Dir8::E),
        ];
        // Round the first mound to its entrance at (10, 13) and go down.
        actions.extend([Action::Move(Dir8::S); 9]);
        actions.extend([Action::Move(Dir8::E); 5]);
        actions.extend([Action::Move(Dir8::N); 3]);
        actions.extend([Action::Wait; 30]);
        actions.extend([Action::Move(Dir8::S); 3]);
        actions
    }

    #[test]
    fn a_recorded_expedition_replays_to_the_same_state() {
        let run = |seed| {
            let mut w = World::new_demo(seed);
            let mut log = Vec::new();
            for action in script(&w) {
                log.extend(w.perform(action));
            }
            (w, log)
        };
        let (a, log_a) = run(2026);
        let (b, log_b) = run(2026);
        assert_eq!(log_a, log_b);
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        assert!(a.time() > 40 * TURN, "the script should mostly succeed");
        for down in [true, false] {
            assert!(log_a.contains(&Event::LevelChanged { down }));
        }

        // Another seed gives another story.
        let (c, _) = run(2027);
        assert_ne!(format!("{a:?}"), format!("{c:?}"));
    }

    use crate::background::Background;
    use crate::tile::Tile;

    fn game(background: Background, seed: u64) -> World {
        World::new_practice(seed, "Tester", background.character(), Some(background))
    }

    /// Stands the looter in front of the stuck door of the first barrow.
    fn at_the_stuck_door(w: &mut World) -> (StructureId, GridPos) {
        let y = (8..14)
            .find(|&y| w.levels[1].tile(8, y) == Tile::Doorway)
            .unwrap();
        let door = w.levels[1].cell(8, y).unwrap().structures[0];
        // These are about the door, not about what waits behind it or
        // what the noise brings.
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        w.no_wandering = true;
        w.player_mut().pos = GridPos::new(1, 9, y);
        w.refresh_sight();
        (door, GridPos::new(1, 8, y))
    }

    fn worn(w: &World, slot: EquipSlot) -> Option<ItemKind> {
        w.player().equipment[slot.index()].map(|i| w.item(i).kind)
    }

    fn carried_kinds(w: &World) -> Vec<ItemKind> {
        w.carried_items().iter().map(|i| w.item(*i).kind).collect()
    }

    #[test]
    fn a_new_looter_has_their_ratings_name_and_kit() {
        let w = game(Background::Knight, 3);
        assert_eq!(w.player().name, "Tester");
        assert_eq!(w.player().character, Background::Knight.character());
        assert_eq!(w.player().stamina, w.player().character.stamina_pool());
        assert_eq!(worn(&w, EquipSlot::MainHand), Some(ItemKind::Sword));
        assert_eq!(worn(&w, EquipSlot::OffHand), Some(ItemKind::Shield));
        // The mail goes over the common tunic, and a surcoat over that.
        assert_eq!(worn(&w, EquipSlot::Body), Some(ItemKind::ChainmailCoat));
        assert_eq!(worn(&w, EquipSlot::Under), Some(ItemKind::LinenTunic));
        assert_eq!(worn(&w, EquipSlot::Over), Some(ItemKind::Surcoat));
        assert_eq!(worn(&w, EquipSlot::Feet), Some(ItemKind::LeatherBoots));
        let torches = carried_kinds(&w)
            .iter()
            .filter(|k| **k == ItemKind::Torch)
            .count();
        assert_eq!(torches, 2);

        let w = game(Background::Thief, 3);
        let kinds = carried_kinds(&w);
        for kind in [ItemKind::Dagger, ItemKind::Crowbar, ItemKind::Rope] {
            assert!(kinds.contains(&kind), "a thief carries a {}", kind.name());
        }
        let w = game(Background::Gravedigger, 3);
        let torches = carried_kinds(&w)
            .iter()
            .filter(|k| **k == ItemKind::Torch)
            .count();
        assert_eq!(torches, 5);

        // No background: the common kit and nothing in the hands.
        let w = World::new_practice(3, "Nobody", crate::rules::Character::default(), None);
        assert_eq!(worn(&w, EquipSlot::MainHand), None);
        assert_eq!(worn(&w, EquipSlot::Body), None);
        assert_eq!(worn(&w, EquipSlot::Under), Some(ItemKind::LinenTunic));
        assert_eq!(worn(&w, EquipSlot::Feet), Some(ItemKind::Sandals));
        assert!(w.player_bag().is_some());
    }

    #[test]
    fn every_background_starts_with_everything_in_its_kit() {
        for b in Background::ALL {
            let w = game(b, 11);
            let kinds = carried_kinds(&w);
            for (kind, _) in b.kit() {
                let want = b.kit().iter().filter(|(k, _)| k == kind).count();
                let have = kinds.iter().filter(|k| *k == kind).count();
                assert!(have >= want, "{} is missing a {}", b.name(), kind.name());
            }
        }
    }

    #[test]
    fn a_stuck_door_is_found_by_trying_it() {
        let mut w = game(Background::Thief, 4);
        let (door, pos) = at_the_stuck_door(&mut w);
        assert_eq!(
            w.default_interaction(pos),
            Some((InteractionTarget::Structure(door), Interaction::Open))
        );
        let events = w.interact(InteractionTarget::Structure(door), Interaction::Open);
        assert_eq!(
            events[0],
            Event::Message("The door is stuck fast. It will have to be forced.".into())
        );
        assert_eq!(w.turn(), 1);
        assert_eq!(w.structure(door).state, OpenState::Closed);
        assert_eq!(
            w.default_interaction(pos),
            Some((InteractionTarget::Structure(door), Interaction::Force))
        );
    }

    #[test]
    fn thief_and_barbarian_have_different_odds_on_the_same_door() {
        let thief = game(Background::Thief, 4);
        let barbarian = game(Background::Barbarian, 4);
        // Thief: 2d6 + Strength 2 + Might 1 + crowbar 0 against 10.
        assert_eq!(thief.force_chance(), 58);
        // Barbarian: 2d6 + Strength 4 + Might 4, bare-handed without penalty.
        assert_eq!(barbarian.force_chance(), 97);
        assert_eq!(barbarian.force_modifiers(), vec![]);

        // Take the crowbar away and the thief is down to bare hands.
        let mut thief = thief;
        let (crowbar, _) = thief.best_tool(ItemKind::Crowbar).unwrap();
        thief.perform(Action::MoveItem(crowbar, ItemDest::Ground));
        assert_eq!(
            thief.force_modifiers(),
            vec![crate::check::Modifier::new("bare hands", -4)]
        );
        assert_eq!(thief.force_chance(), 8);
    }

    #[test]
    fn forcing_rolls_dice_takes_time_and_stamina_and_opens_the_door() {
        let mut w = game(Background::Barbarian, 9);
        let (door, pos) = at_the_stuck_door(&mut w);
        let pool = w.player().stamina;
        let mut attempts = 0;
        while w.structure(door).state == OpenState::Closed {
            attempts += 1;
            assert!(attempts < 20);
            let before = w.turn();
            let events = w.interact(InteractionTarget::Structure(door), Interaction::Force);
            let Some(Event::Check(roll)) = events.iter().find(|e| matches!(e, Event::Check(_)))
            else {
                panic!("no dice in {events:?}");
            };
            assert_eq!(roll.skill, Skill::Might);
            assert_eq!(roll.target, 10);
            assert!(roll.describe().starts_with("Might: 2d6 ("));
            let spent = w.turn() - before;
            assert!(spent == 5 || (roll.critical && spent == 2), "{spent} turns");
            assert_eq!(roll.success, w.structure(door).state == OpenState::Open);
        }
        assert_eq!(w.structure(door).stuck, Stuck::No);
        assert!(w.player().stamina < pool);
        assert!(w.is_passable(pos));
        // Once forced it is an ordinary door.
        w.interact(InteractionTarget::Structure(door), Interaction::Close);
        assert_eq!(w.structure(door).state, OpenState::Closed);
        let events = w.interact(InteractionTarget::Structure(door), Interaction::Open);
        assert_eq!(events[0], Event::Message("You open the door.".into()));
    }

    #[test]
    fn the_barbarian_gets_through_far_more_often_than_the_bare_handed_thief() {
        let tries = 400;
        let opened = |b: Background, drop_crowbar: bool| {
            let mut w = game(b, 21);
            if drop_crowbar {
                if let Some((crowbar, _)) = w.best_tool(ItemKind::Crowbar) {
                    w.perform(Action::MoveItem(crowbar, ItemDest::Ground));
                }
            }
            let (door, _) = at_the_stuck_door(&mut w);
            let mut wins = 0;
            for _ in 0..tries {
                w.player_mut().stamina = 10;
                // Hours at a door in the dark would break anyone.
                w.player_mut().dread = 0;
                w.set_stuck(door);
                let events = w.interact(InteractionTarget::Structure(door), Interaction::Force);
                if w.structure(door).state == OpenState::Open {
                    wins += 1;
                    w.interact(InteractionTarget::Structure(door), Interaction::Close);
                }
                assert!(events.iter().any(|e| matches!(e, Event::Check(_))));
            }
            wins
        };
        let barbarian = opened(Background::Barbarian, false);
        let thief = opened(Background::Thief, true);
        assert!(barbarian > tries * 9 / 10, "barbarian opened {barbarian}");
        assert!(thief < tries / 5, "thief opened {thief}");
    }

    #[test]
    fn stamina_runs_out_and_comes_back_with_rest() {
        let mut w = game(Background::Mage, 4);
        let (door, _) = at_the_stuck_door(&mut w);
        w.player_mut().stamina = 0;
        w.set_stuck(door);
        let before = w.turn();
        let events = w.interact(InteractionTarget::Structure(door), Interaction::Force);
        assert_eq!(
            events,
            vec![Event::Message(
                "You are too spent to try. Rest first.".into()
            )]
        );
        assert_eq!(w.turn(), before);
        // One point for every five turns of rest.
        for _ in 0..10 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.player().stamina, 2);
        // Walking gives it back six times slower.
        let pool = w.player().character.stamina_pool();
        w.player_mut().stamina = pool - 1;
        w.player_mut().pos = GridPos::new(0, 30, 30);
        for step in 0..30 {
            let dir = if step % 2 == 0 { Dir8::E } else { Dir8::W };
            w.perform(Action::Move(dir));
        }
        assert_eq!(w.player().stamina, pool);
        // Never above the pool.
        for _ in 0..20 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.player().stamina, pool);
    }
}
