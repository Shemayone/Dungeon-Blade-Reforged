//! A claim ends with the dig. The live gang's burial is the source of
//! ownership, so a rout, a change of destination or an opened grave needs
//! no separate expiry timer. Only warnings and spent replies need saving.
use crate::action::cost;
use crate::{
    check, Approach, Band, Difficulty, Event, Interaction, InteractionTarget, Job, Modifier,
    ParleyOffer, Skill, Standing, StructureId, StructureKind, TombState, World,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Claims {
    // Live gang and mound zone. Changing lids within a cairn gives no
    // second chance at talking the same crew off the same ground.
    dealings: BTreeMap<(usize, u16), Dealing>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Dealing {
    warned_on: Option<u32>,
    tried: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    buyout_percent: u32,
    least_silver: u32,
    most_silver: u32,
    bargain: Difficulty,
    talk_turns: u32,
    kept_word: i8,
    spell_damage: i8,
    trespass: i8,
}

impl Rules {
    fn parse(source: &str) -> Result<Self, String> {
        let r: Self = ron::from_str(source).map_err(|e| e.to_string())?;
        if !(1..=100).contains(&r.buyout_percent)
            || !(1..=r.most_silver).contains(&r.least_silver)
            || r.most_silver.checked_mul(10).is_none()
            || r.talk_turns == 0
            || r.talk_turns.checked_mul(cost::WAIT).is_none()
            || !(1..=3).contains(&r.kept_word)
            || !(-3..=-1).contains(&r.spell_damage)
            || !(-3..=-1).contains(&r.trespass)
        {
            return Err("Invalid terms for a cairn claim".into());
        }
        Ok(r)
    }
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    crate::country::load(
        "data/territory.ron",
        include_str!("../../../data/territory.ron"),
        Rules::parse,
    )
});

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    claim: String,
    last: String,
    marching: String,
    warned: String,
    warning: String,
    spell: String,
    challenged: String,
    buy: String,
    short: String,
    terms: String,
    contest: String,
    contest_terms: String,
    regard: String,
    paid: String,
    won: String,
    refused: String,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    crate::country::load(
        "data/text/territory.ron",
        include_str!("../../../data/text/territory.ron"),
        |s| ron::from_str(s).map_err(|e| e.to_string()),
    )
});

#[derive(Clone, Copy)]
struct Claim {
    goal: StructureId,
    zone: u16,
    dealing: Dealing,
}

impl World {
    fn cairn_claim(&self, g: usize) -> Option<Claim> {
        let gang = self.gangs.get(g)?;
        let goal = gang.goal?;
        let lid = self.structures.get(goal.0 as usize)?;
        if gang.band != Band::Looters
            || matches!(gang.standing, Standing::Foes | Standing::Routed)
            || lid.gone
            || lid.hidden
            || lid.state != crate::OpenState::Closed
            || lid.burial?.state == TombState::Plundered
            || !self.is_crypt_level(lid.pos.level)
            || !gang.members.iter().any(|&id| self.actor(id).alive)
            || self.compact_with(g)
        {
            return None;
        }
        let zone = self.zone_at(lid.pos);
        self.mounds.get(zone.checked_sub(1)? as usize)?;
        let dealing = self
            .crews
            .claims
            .dealings
            .get(&(g, zone))
            .copied()
            .unwrap_or_default();
        Some(Claim {
            goal,
            zone,
            dealing,
        })
    }

    /// The same place name and trailhead bearing as a rival report.
    pub fn claim_caption(&self, g: usize) -> Option<String> {
        let claim = self.cairn_claim(g)?;
        let warned = claim.dealing.warned_on == Some(self.restocks);
        // The procession report just above this already names the cairn.
        if self.procession_member(self.gangs[g].leader) {
            return Some(
                if warned {
                    &WORDS.warned
                } else {
                    &WORDS.marching
                }
                .clone(),
            );
        }
        let line = if warned { &WORDS.last } else { &WORDS.claim };
        Some(line.replace("{place}", &self.mound_place(usize::from(claim.zone - 1))))
    }

    fn claim_price(&self, goal: StructureId) -> u32 {
        let lid = self.structure(goal);
        let guess = self.reckoned_at(lid.burial.expect("live claim"), lid.pos);
        (guess * RULES.buyout_percent)
            .div_ceil(100)
            .clamp(RULES.least_silver, RULES.most_silver)
    }

    fn claim_modifiers(&self, g: usize) -> Vec<Modifier> {
        let goodwill = self.crew_regard(g);
        if goodwill == 0 {
            Vec::new()
        } else {
            vec![Modifier::new(&WORDS.regard, goodwill)]
        }
    }

    pub(crate) fn claim_offers(&self, g: usize) -> Vec<ParleyOffer> {
        let Some(claim) = self.cairn_claim(g) else {
            return Vec::new();
        };
        if !matches!(self.standing(g), Standing::Truce | Standing::Friends) {
            return Vec::new();
        }
        let silver = self.claim_price(claim.goal);
        let live = self.purse() >= silver * 10;
        let mut rows = vec![ParleyOffer {
            approach: Approach::BuyClaim(g, claim.goal),
            label: WORDS.buy.replace("{silver}", &silver.to_string()),
            note: if live { &WORDS.terms } else { &WORDS.short }.clone(),
            live,
        }];
        if !claim.dealing.tried {
            let chance = check::chance(
                &self.player().character,
                Skill::Bargain,
                RULES.bargain,
                &self.claim_modifiers(g),
            );
            rows.push(ParleyOffer {
                approach: Approach::ContestClaim(g, claim.goal),
                label: WORDS.contest.replace("{chance}", &chance.to_string()),
                note: WORDS.contest_terms.clone(),
                live: true,
            });
        }
        rows
    }

    /// player_parley has checked the exact offer (crew, lid, reach and
    /// live price). Losing the argument leaves every other reply open.
    pub(crate) fn negotiate_claim(
        &mut self,
        g: usize,
        approach: Approach,
        events: &mut Vec<Event>,
    ) -> u32 {
        let Some(claim) = self.cairn_claim(g) else {
            return cost::FREE;
        };
        match approach {
            Approach::BuyClaim(crew, goal) if crew == g && goal == claim.goal => {
                let silver = self.claim_price(goal);
                // pay spends carried coins first. Never extend the fence's
                // credit into the field.
                if self.purse() < silver * 10 || !self.pay(silver * 10, events) {
                    return cost::FREE;
                }
                self.gangs[g].haul += silver;
                events.push(Event::Paid);
                self.remember_crew(g, RULES.kept_word, events);
                events.push(Event::Message(self.slots(g, &WORDS.paid)));
            }
            Approach::ContestClaim(crew, goal)
                if crew == g && goal == claim.goal && !claim.dealing.tried =>
            {
                self.crews
                    .claims
                    .dealings
                    .entry((g, claim.zone))
                    .or_default()
                    .tried = true;
                let modifiers = self.claim_modifiers(g);
                let character = self.player().character.clone();
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Bargain,
                    RULES.bargain,
                    modifiers,
                );
                let won = result.success;
                events.push(Event::Check(result));
                if !won {
                    events.push(Event::Message(self.slots(g, &WORDS.refused)));
                    self.crew_says(g, events, false);
                    return self.talked(self.player().pos, RULES.talk_turns, events);
                }
                events.push(Event::Message(self.slots(g, &WORDS.won)));
            }
            _ => return cost::FREE,
        }
        self.talking = None;
        self.hailed = None;
        if !self.recall_procession(g) {
            self.send_off(g);
        }
        self.talked(self.player().pos, RULES.talk_turns, events)
    }

    /// A witness has to see the looter and be close enough to hail.
    fn witnessed_claim(&self, id: StructureId) -> Option<(usize, Claim)> {
        let target = self.structure(id);
        let here = self.player().pos;
        if target.gone || target.burial.is_none() || !self.is_crypt_level(target.pos.level) {
            return None;
        }
        let zone = self.zone_at(target.pos);
        (0..self.gangs.len()).find_map(|g| {
            let claim = self.cairn_claim(g)?;
            (claim.zone == zone
                && self.gangs[g].members.iter().any(|&m| {
                    let actor = self.actor(m);
                    actor.alive
                        && actor.pos.level == here.level
                        && actor.pos.distance(here) <= crate::faction::HAIL
                        && self.creature_sees_player(m)
                }))
            .then_some((g, claim))
        })
    }

    /// A first warning and a repeat are shared across hand work and magic.
    fn first_warning(&mut self, g: usize, claim: Claim, events: &mut Vec<Event>) -> bool {
        if claim.dealing.warned_on == Some(self.restocks) {
            events.push(Event::Message(self.slots(g, &WORDS.challenged)));
            self.remember_crew(g, RULES.trespass, events);
            self.make_foes(g, events);
            return false;
        }

        self.crews
            .claims
            .dealings
            .entry((g, claim.zone))
            .or_default()
            .warned_on = Some(self.restocks);
        true
    }

    /// Only a player's spell actually opening a grave calls this. The
    /// magic has already been paid for. Let it resolve normally, including
    /// traps and shared finds. Several lids in one cast are one offence.
    pub(crate) fn spell_lifts_lid(
        &mut self,
        id: StructureId,
        noticed: &mut Vec<usize>,
        events: &mut Vec<Event>,
    ) {
        if self.structure(id).state != crate::OpenState::Closed {
            return;
        }
        let Some((g, claim)) = self.witnessed_claim(id) else {
            return;
        };
        if noticed.contains(&g) {
            return;
        }
        noticed.push(g);
        if self.first_warning(g, claim, events) {
            self.remember_crew(g, RULES.spell_damage, events);
            events.push(Event::Message(self.slots(g, &WORDS.spell)));
        }
    }

    /// A claim covers work on intact burials anywhere in that cairn.
    /// Crossing the stair, looking, and picking up loose objects stay free.
    pub(crate) fn guard_claim(
        &mut self,
        id: StructureId,
        interaction: Interaction,
        events: &mut Vec<Event>,
    ) -> bool {
        let target = self.structure(id);
        if !matches!(
            interaction,
            Interaction::Open
                | Interaction::Break
                | Interaction::Unlock
                | Interaction::Lift
                | Interaction::Smash
                | Interaction::Rummage
                | Interaction::Work(Job::DigGrave | Job::PryLid)
        ) || !self.player().pos.is_adjacent(target.pos)
        {
            return false;
        }
        let Some((g, claim)) = self.witnessed_claim(id) else {
            return false;
        };
        // Open and the direct job are two ways to work the same lid.
        let intent = match (target.kind, interaction) {
            (StructureKind::Sarcophagus, Interaction::Work(Job::PryLid)) => Interaction::Open,
            _ => interaction,
        };
        if !self
            .interactions_at(target.pos)
            .contains(&(InteractionTarget::Structure(id), intent))
            || !self.first_warning(g, claim, events)
        {
            return false;
        }
        // Give the looter the whole decision back before charging time,
        // starting a task, rolling the lid or springing a trap.
        events.push(Event::Message(self.slots(g, &WORDS.warning)));
        if matches!(
            self.standing(g),
            Standing::Parley | Standing::Truce | Standing::Friends
        ) {
            self.talking = Some(g);
            self.talking_dead = None;
            self.hailed = None;
            events.push(Event::Parley);
            self.crew_says(g, events, true);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, ActorKind, Background, Burial, GridPos, Mood, MoundState, Rank};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(crate::field::CRYPTS, x, y)
    }

    // One hill, two offerings. The crew has its own lid to work on while
    // the looter reaches for a different burial in the same cairn.
    fn claimed() -> (World, usize, StructureId, StructureId) {
        let mut w = World::from_rows(
            &[
                "############",
                "#..........#",
                "#.@........#",
                "#..........#",
                "############",
            ],
            Background::Thief,
            9,
        );
        w.mounds.push((GridPos::new(0, 7, 2), MoundState::Open));
        for x in 1..11 {
            for y in 1..4 {
                w.levels[1].set_zone(x, y, 1);
            }
        }
        let lid = w.spawn_structure(StructureKind::Coffin, at(9, 2));
        let urn = w.spawn_structure(StructureKind::Urn, at(2, 3));
        for s in [lid, urn] {
            w.bury(s, Burial::new(Rank::Warrior, 2, TombState::SealedDry));
        }
        w.rivals.push(crate::Rival {
            name: "The lanterns".into(),
            leader: "Whistle".into(),
            members: 2,
            home: 0,
            haul: 0,
            opened: 0,
            lost: false,
        });
        let members =
            [at(4, 2), at(4, 1)].map(|p| w.spawn_actor(ActorKind::RivalLooter, p).unwrap());
        let g = w.form_gang(&members).unwrap();
        assert_eq!(w.gangs[g].goal, Some(lid));
        w.gangs[g].mood = Some(Mood::Wary);
        w.gangs[g].standing = Standing::Truce;
        w.talking = Some(g);
        w.refresh_sight();
        (w, g, lid, urn)
    }

    fn smash(urn: StructureId) -> Action {
        Action::Interact(InteractionTarget::Structure(urn), Interaction::Smash)
    }

    fn quiet_coffin(w: &mut World, pos: GridPos) -> StructureId {
        let lid = w.spawn_structure(StructureKind::Coffin, pos);
        let mut burial = Burial::new(Rank::Warrior, 2, TombState::SealedDry);
        burial.lying = Some(crate::loot::Lying::Quiet);
        w.bury(lid, burial);
        lid
    }

    #[test]
    fn one_spell_opening_two_graves_counts_once_and_preserves_a_lid_trap() {
        use crate::ritual::{Outcome, Ritual};
        let (mut w, g, _, urn) = claimed();
        w.perform(Action::Parley(Approach::Leave));
        let first = quiet_coffin(&mut w, at(1, 2));
        let second = quiet_coffin(&mut w, at(3, 3));
        let trap = w.attach_trap(crate::trap::TrapKind::Crossbow, first, 1);
        let mut events = Vec::new();
        w.arcane_complete(Ritual::Unseal, Outcome::Success, &mut events);
        assert!(w.structure(first).burial.is_none() && w.structure(second).burial.is_none());
        assert!(w.traps()[trap].is_armed());
        assert_eq!(w.crew_regard(g), i32::from(RULES.spell_damage));
        assert_eq!(w.standing(g), Standing::Truce);
        assert!(events.contains(&Event::Message(w.slots(g, &WORDS.spell))));
        assert!(!events.contains(&Event::Parley));
        assert!(!w.guard_claim(urn, Interaction::Smash, &mut events));
        assert_eq!(w.standing(g), Standing::Foes);
    }

    #[test]
    fn fire_hands_after_a_warning_starts_a_fight_but_ambient_fire_does_not() {
        use crate::spells::{Aim, Power, Spell};
        let (mut w, g, _, urn) = claimed();
        let pos = at(3, 3);
        let lid = quiet_coffin(&mut w, pos);
        let trap = w.attach_trap(crate::trap::TrapKind::Crossbow, lid, 1);
        assert!(w.perform(smash(urn)).contains(&Event::Parley));
        w.perform(Action::Parley(Approach::Leave));
        let mut events = Vec::new();
        w.ignite_at(at(3, 2), 3, &mut events);
        assert!(w.burning(at(3, 2)));
        assert_eq!(w.standing(g), Standing::Truce);
        w.arcane_cast(
            Spell::FireHands,
            Aim::new(pos),
            Power::Critical,
            1,
            &mut events,
        );
        assert!(w.structure(lid).broken && w.traps()[trap].sprung);
        assert_eq!(w.standing(g), Standing::Foes);
        assert_eq!(w.crew_regard(g), i32::from(RULES.trespass));
    }

    #[test]
    fn a_partner_can_raise_the_promised_lid_by_magic() {
        use crate::ritual::{Outcome, Ritual};
        let (mut w, g, _, _) = claimed();
        let lid = quiet_coffin(&mut w, at(3, 2));
        w.gangs[g].goal = Some(lid);
        w.make_compact(g, false, &mut Vec::new());
        assert!(w.compact_with(g));
        w.arcane_complete(Ritual::Unseal, Outcome::Success, &mut Vec::new());
        assert_eq!(w.completed_rival_digs(), 1);
        assert!(!w.compact_with(g));
        assert!(w.crew_regard(g) > 0);
        assert_eq!(w.crews.claims, Claims::default());
    }

    #[test]
    fn they_name_the_mound_and_warn_before_turning_on_a_witnessed_intruder() {
        let (mut w, g, _, urn) = claimed();
        let about = w.parley().unwrap().about;
        assert!(about.contains(&w.mound_place(0)));
        w.perform(Action::Parley(Approach::Leave));
        let before = w.time;
        let events = w.perform(smash(urn));
        assert!(events.contains(&Event::Parley));
        assert_eq!(w.time, before);
        assert!(w.structure(urn).burial.is_some());
        assert_eq!(w.standing(g), Standing::Truce);
        assert_ne!(w.parley().unwrap().about, about);
        let mut loaded: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        loaded.refresh_sight();
        loaded.perform(Action::Parley(Approach::Leave));
        loaded.perform(smash(urn));
        assert_eq!(loaded.standing(g), Standing::Foes);
        assert_eq!(loaded.crew_regard(g), i32::from(RULES.trespass));
        assert!(loaded.claim_caption(g).is_none());
        assert!(loaded.parley().is_none());
    }

    #[test]
    fn a_claim_cannot_be_policed_through_stone_or_across_a_border() {
        let (mut w, g, lid, urn) = claimed();
        let mut events = Vec::new();
        assert!(!w.guard_claim(urn, Interaction::Examine, &mut events));
        assert!(
            !w.guard_claim(lid, Interaction::Open, &mut events),
            "too far away"
        );
        assert!(
            !w.guard_claim(urn, Interaction::Unlock, &mut events),
            "no lock"
        );
        w.levels[1].set_zone(2, 3, 2);
        assert!(!w.guard_claim(urn, Interaction::Smash, &mut events));
        w.levels[1].set_zone(2, 3, 1);
        for y in 1..4 {
            w.levels[1].set_tile(
                3,
                y,
                crate::Tile::Wall(crate::tile::WallPiece::Horizontal(0)),
            );
        }
        w.refresh_sight();
        assert!(w
            .gang_alive(g)
            .into_iter()
            .all(|m| !w.creature_sees_player(m)));
        assert!(!w.guard_claim(urn, Interaction::Smash, &mut events));
        assert!(events.is_empty());
        assert_eq!(w.crews.claims, Claims::default());
        w.perform(smash(urn));
        assert!(w.structure(urn).gone);
        assert_eq!(w.standing(g), Standing::Truce);
    }

    #[test]
    fn the_price_comes_from_the_purse_and_buys_one_real_withdrawal() {
        let (mut w, g, lid, urn) = claimed();
        let price = w.claim_price(lid);
        let buy = Action::Parley(Approach::BuyClaim(g, lid));
        w.camp.banked = price * 10;
        let purse = w.purse();
        assert!(w.pay(purse, &mut Vec::new()));
        let start = w.time;
        let row = w.claim_offers(g).remove(0);
        assert!(!row.live && row.label.contains(&price.to_string()));
        assert!(!w.perform(buy).contains(&Event::Paid));
        assert_eq!((w.time, w.purse(), w.camp.banked), (start, 0, price * 10));
        w.earn(price * 10, &mut Vec::new());
        assert!(w.claim_offers(g)[0].live);
        let mut replay = crate::save::Replay::new(&w);
        replay.actions.push(buy);
        assert!(w.perform(buy).contains(&Event::Paid));
        assert!(w == replay.run());
        assert_eq!((w.purse(), w.camp.banked), (0, price * 10));
        assert_eq!(w.gangs[g].haul, price);
        assert_eq!(w.crew_regard(g), i32::from(RULES.kept_word));
        assert_eq!(w.standing(g), Standing::Routed);
        assert!(w.gangs[g].goal.is_none());
        assert!(w.structure(lid).burial.is_some());
        assert!(!w.perform(buy).contains(&Event::Paid));
        assert_eq!(w.gangs[g].haul, price);
        w.perform(smash(urn));
        assert!(w.structure(urn).gone);
    }

    #[test]
    fn a_failed_argument_leaves_a_buyout_and_no_reroll_even_on_reload() {
        let (base, g, lid, _) = claimed();
        let contest = Action::Parley(Approach::ContestClaim(g, lid));
        let mut outcomes = [false; 2];
        for seed in 0..100 {
            let mut w = base.clone();
            w.play_rng = crate::rng::Rng::new(seed);
            let purse = w.purse();
            let events = w.perform(contest);
            let check = events
                .iter()
                .find_map(|e| match e {
                    Event::Check(c) if c.skill == Skill::Bargain => Some(c),
                    _ => None,
                })
                .unwrap();
            assert_eq!(check.difficulty, Some(RULES.bargain));
            assert_eq!(w.purse(), purse);
            if check.success {
                assert!(w.gangs[g].goal.is_none());
                assert_eq!(w.standing(g), Standing::Routed);
            } else {
                assert_eq!(w.gangs[g].goal, Some(lid));
                assert_eq!(w.standing(g), Standing::Truce);
                let mut loaded: World =
                    postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
                loaded.refresh_sight();
                let rows = loaded.claim_offers(g);
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].approach, Approach::BuyClaim(g, lid));
                let at = loaded.time;
                let rng = loaded.play_rng.clone();
                assert!(!loaded
                    .perform(contest)
                    .iter()
                    .any(|e| matches!(e, Event::Check(_))));
                assert_eq!(loaded.time, at);
                assert_eq!(loaded.play_rng, rng);
            }
            outcomes[usize::from(check.success)] = true;
            if outcomes == [true, true] {
                break;
            }
        }
        assert_eq!(outcomes, [true, true]);
    }

    #[test]
    fn a_compact_supersedes_the_claim_even_after_a_warning() {
        let (mut w, g, lid, urn) = claimed();
        assert!(w.perform(smash(urn)).contains(&Event::Parley));
        w.perform(Action::Parley(Approach::Compact(g, lid)));
        assert!(w.compact_with(g));
        assert!(w.claim_caption(g).is_none());
        assert!(w.claim_offers(g).is_empty());
        w.perform(smash(urn));
        assert!(w.structure(urn).gone);
        assert_eq!(w.standing(g), Standing::Truce);
    }

    #[test]
    fn a_lower_cairn_shares_the_claim_but_a_witness_must_be_on_the_same_floor() {
        let (mut w, g, _, urn) = claimed();
        w.levels.push(crate::Level::new(12, 5));
        w.levels.push(crate::Level::new(12, 5));
        w.levels[2].set_tile(9, 2, crate::Tile::EarthFloor);
        w.levels[2].set_zone(9, 2, 1);
        let lower = w.spawn_structure(StructureKind::Coffin, GridPos::new(2, 9, 2));
        w.bury(lower, Burial::new(Rank::Warrior, 2, TombState::SealedDry));
        w.gangs[g].goal = Some(lower);
        assert!(w.claim_caption(g).is_none(), "level two alone is no cairn");
        w.setting.hex = Some(crate::country::map().field(0));
        w.camp.level = Some(3);
        assert!(w.claim_caption(g).is_some());
        assert!(w.guard_claim(urn, Interaction::Smash, &mut Vec::new()));
        for m in w.gang_alive(g) {
            w.actor_mut(m).pos.level = 2;
        }
        assert!(!w.guard_claim(urn, Interaction::Smash, &mut Vec::new()));
        assert_eq!(w.standing(g), Standing::Truce);
    }

    #[test]
    fn an_old_reply_never_pays_a_new_party_or_buys_a_different_grave() {
        let (mut w, g, lid, urn) = claimed();
        w.earn(1000, &mut Vec::new());
        let purse = w.purse();
        let clock = w.time;
        let original = w.clone();
        let offers = w.parley_offers();
        assert_eq!(offers.first().unwrap().approach, Approach::News);
        assert_eq!(offers.last().unwrap().approach, Approach::Leave);
        assert!(w == original, "prices and odds are pure queries");
        w.perform(Action::Parley(Approach::BuyClaim(g + 1, lid)));
        w.gangs[g].goal = Some(urn);
        w.perform(Action::Parley(Approach::BuyClaim(g, lid)));
        w.perform(Action::Parley(Approach::ContestClaim(g, lid)));
        assert_eq!((w.purse(), w.time), (purse, clock));
        assert_eq!(w.gangs[g].goal, Some(urn));
        assert_eq!(w.crews.claims, Claims::default());
        w.gangs[g].goal = Some(lid);
        w.structures[lid.0 as usize].burial = None;
        assert!(w.claim_offers(g).is_empty());
        assert!(w.claim_caption(g).is_none());
    }
}
