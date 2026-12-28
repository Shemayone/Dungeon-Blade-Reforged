//! A bargain with a crew for one real burial. The crew keeps walking and
//! fighting on its own. Whoever lifts first, only joining them at that
//! particular lid shares the actual finds.
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemId, ItemKind, ItemLocation, Make, OpenState, StructureId};
use crate::faction::{Approach, Band, ParleyOffer, Standing};
use crate::loot::{self, Find, TombState};
use crate::noise::Sound;
use crate::rules::Skill;
use crate::travel::Mark;
use crate::{Event, World};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Terms {
    gang: usize,
    tomb: StructureId,
    share: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Compact {
    active: Option<Terms>,
    mark: Option<Mark>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    share: u32,
    bargain: Difficulty,
    won: u32,
    lost: u32,
    extra_work: u32,
    kept: i8,
    broken: i8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lines {
    take: String,
    bargain: String,
    terms: String,
    regard: String,
    deal: String,
    lift: String,
    mark: String,
    caption: String,
    divided: String,
    report: String,
    bare: String,
    nothing: String,
    absent: String,
    broken: String,
    lost: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let rules: Rules =
        ron::from_str(include_str!("../../../data/compact.ron")).expect("data/compact.ron");
    assert!(
        0 < rules.lost && rules.lost < rules.share && rules.share < rules.won && rules.won < 100
    );
    assert!(rules.extra_work > 0 && rules.extra_work < crate::faction::WORK_TURNS);
    assert!(rules.kept > 0 && rules.broken < 0);
    rules
});

static WORDS: LazyLock<Lines> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/compact.ron")).expect("data/text/compact.ron")
});

impl World {
    /// Rumours and room-level plans do not promise a specific unopened lid.
    fn compact_target(&self, g: usize) -> Option<StructureId> {
        let gang = self.gangs.get(g)?;
        let tomb = gang.goal?;
        let st = self.structures.get(tomb.0 as usize)?;
        (gang.band == Band::Looters
            && matches!(gang.standing, Standing::Truce | Standing::Friends)
            && !gang.members.is_empty()
            && self.actor(gang.leader).alive
            && !st.gone
            && !st.hidden
            && st.state == OpenState::Closed
            && st.burial.is_some_and(|b| b.state != TombState::Plundered))
        .then_some(tomb)
    }

    pub(crate) fn compact_with(&self, g: usize) -> bool {
        self.crews.compact.active.is_some_and(|deal| deal.gang == g)
    }

    fn compact_words(&self, deal: Terms, template: &str) -> String {
        self.slots(deal.gang, template)
            .replace("{tomb}", self.structure_name(deal.tomb))
            .replace("{level}", &self.structure(deal.tomb).pos.level.to_string())
            .replace("{share}", &deal.share.to_string())
    }

    pub(crate) fn compact_caption(&self, g: usize) -> Option<String> {
        let deal = self.crews.compact.active.filter(|d| d.gang == g)?;
        Some(self.compact_words(deal, &WORDS.caption))
    }

    fn compact_modifiers(&self, g: usize) -> Vec<Modifier> {
        let regard = self.crew_regard(g);
        if regard == 0 {
            vec![]
        } else {
            vec![Modifier::new(&WORDS.regard, regard)]
        }
    }

    pub(crate) fn compact_offers(&self, g: usize) -> Vec<ParleyOffer> {
        let Some(tomb) = self.compact_target(g) else {
            return vec![];
        };
        if self.crews.compact.active.is_some() {
            return vec![];
        }
        let chance = check::chance(
            &self.player().character,
            Skill::Bargain,
            RULES.bargain,
            &self.compact_modifiers(g),
        );
        let offer = |approach, label| ParleyOffer {
            approach,
            label,
            note: WORDS.terms.replace("{tomb}", self.structure_name(tomb)),
            live: true,
        };
        vec![
            offer(
                Approach::Compact(g, tomb),
                WORDS.take.replace("{share}", &RULES.share.to_string()),
            ),
            offer(
                Approach::BargainCompact(g, tomb),
                WORDS
                    .bargain
                    .replace("{won}", &RULES.won.to_string())
                    .replace("{lost}", &RULES.lost.to_string())
                    .replace("{chance}", &chance.to_string()),
            ),
        ]
    }

    /// The caller checks that the parley is still live. The worse cut on
    /// failure is binding too, so another hail cannot reroll the terms.
    pub(crate) fn make_compact(&mut self, g: usize, bargain: bool, events: &mut Vec<Event>) {
        let Some(tomb) = self.compact_target(g) else {
            return;
        };
        if self.crews.compact.active.is_some() {
            return;
        }
        let share = if bargain {
            let mods = self.compact_modifiers(g);
            let who = self.player().character.clone();
            let roll = check::check(
                &mut self.play_rng,
                &who,
                Skill::Bargain,
                RULES.bargain,
                mods,
            );
            let share = if roll.success { RULES.won } else { RULES.lost };
            events.push(Event::Check(roll));
            share
        } else {
            RULES.share
        };
        let deal = Terms {
            gang: g,
            tomb,
            share,
        };
        self.crews.compact.active = Some(deal);
        self.talking = None;
        self.hailed = None;
        let mark = Mark {
            pos: self.structure(tomb).pos,
            chalk: false,
            text: self.compact_words(deal, &WORDS.mark),
        };
        if !self.marks.contains(&mark) {
            self.crews.compact.mark = Some(mark.clone());
            self.marks.push(mark);
        }
        events.push(Event::Message(self.compact_words(deal, &WORDS.deal)));
        events.push(Event::Message(WORDS.lift.clone()));
    }

    /// Standing by the lid supplies a second pair of hands, never from
    /// above the burial or from the other side of a wall.
    fn at_the_lid(&self, deal: Terms) -> bool {
        let here = self.player().pos;
        let leader = self.actor(self.gangs[deal.gang].leader);
        let at = self.structure(deal.tomb).pos;
        self.death().is_none()
            && !self.player().health.is_down()
            && here.is_adjacent(at)
            && self.in_plain_view(here, at)
            && leader.alive
            && leader.pos.is_adjacent(at)
            && matches!(
                self.standing(deal.gang),
                Standing::Truce | Standing::Friends
            )
    }

    pub(crate) fn compact_help(&self, g: usize, tomb: StructureId) -> u32 {
        match self.crews.compact.active {
            Some(d) if d.gang == g && d.tomb == tomb && self.at_the_lid(d) => RULES.extra_work,
            _ => 0,
        }
    }

    /// An agreement belongs to this target, never the next thing they
    /// choose to loot. The normal betrayal and morale rules still apply.
    pub(crate) fn compact_settle(&mut self, events: &mut Vec<Event>) {
        let Some(deal) = self.crews.compact.active else {
            return;
        };
        if self.death().is_some() {
            self.end_compact();
        } else if self.at_camp()
            || self.abroad().is_some()
            || self.compact_target(deal.gang) != Some(deal.tomb)
        {
            self.end_compact();
            if deal.gang < self.gangs.len() {
                events.push(Event::Message(self.slots(deal.gang, &WORDS.lost)));
            }
        }
    }

    // A replacement leader can have a different name. Retire only the
    // original agreement's mark, keeping the player's own notes.
    fn end_compact(&mut self) {
        self.crews.compact.active = None;
        if let Some(mark) = self.crews.compact.mark.take() {
            self.marks.retain(|m| *m != mark);
        }
    }

    /// Crew turn. If the looter stayed behind, leave the original solo
    /// raid roll, noise and report to the caller.
    pub(crate) fn compact_plunder(
        &mut self,
        g: usize,
        tomb: StructureId,
        events: &mut Vec<Event>,
    ) -> bool {
        let Some(deal) = self
            .crews
            .compact
            .active
            .filter(|d| d.gang == g && d.tomb == tomb)
        else {
            return false;
        };
        self.end_compact();
        if self.compact_target(g) != Some(tomb) || !self.at_the_lid(deal) {
            events.push(Event::Message(self.slots(g, &WORDS.absent)));
            return false;
        }
        // Take the deal first. The ordinary opening callback below must
        // never pay a second share on the same lid.
        let at = self.structure(tomb).pos;
        let st = &mut self.structures[tomb.0 as usize];
        st.state = OpenState::Open;
        st.broken |= st.kind == crate::StructureKind::Coffin || st.locked;
        st.locked = false;
        self.spring_attached(tomb, events);
        let first = self.items.len();
        self.unseal(tomb, events, true);
        self.divide_burial(deal, first, events);
        self.disturb(at, events);
        self.make_noise(
            at,
            crate::noise::loud::DOOR,
            Sound::StoneLid,
            self.gangs[g].leader,
            false,
            events,
        );
        true
    }

    /// Looter turn. The same split applies if both have reached the lid.
    /// A player taking the promised burial alone cannot keep the deal too.
    pub(crate) fn compact_opened(
        &mut self,
        tomb: StructureId,
        first: usize,
        events: &mut Vec<Event>,
    ) {
        let Some(deal) = self.crews.compact.active.filter(|d| d.tomb == tomb) else {
            return;
        };
        self.end_compact();
        if self.at_the_lid(deal) && self.gangs[deal.gang].goal == Some(tomb) {
            self.divide_burial(deal, first, events);
            self.procession_dug(deal.gang);
        } else if self.death().is_none() && !self.player().health.is_down() {
            events.push(Event::Message(self.compact_words(deal, &WORDS.broken)));
            self.remember_crew(deal.gang, RULES.broken, events);
        }
    }

    /// Only newly unsealed ordinary finds participate. Keep story items,
    /// special remains, unnamed gems and one-off finds available to the
    /// looter. Old contents, nearby drops and the player's pack stay put.
    fn compact_lot(&self, tomb: StructureId, id: ItemId) -> Option<(bool, u32)> {
        let st = self.structure(tomb);
        let item = self.item(id);
        let here = match item.location {
            ItemLocation::Ground(at) => at == st.pos,
            ItemLocation::Container(c) => Some(c) == st.container,
            _ => false,
        };
        if !here || item.notable || item.errand.is_some() || item.container.is_some() {
            return None;
        }
        let coin = item.kind == ItemKind::Coins;
        if coin {
            return Some((true, item.value()));
        }
        if !self.is_valuable(id)
            || !item.identified
            || item.kind.is_artifact()
            || matches!(
                item.kind,
                ItemKind::BurialMask
                    | ItemKind::OrganJar
                    | ItemKind::BlackJar
                    | ItemKind::FamilyPapers
                    | ItemKind::GamingPieces
                    | ItemKind::SmallGod
                    | ItemKind::IvoryBox
            )
        {
            return None;
        }
        let worth = item.value() * crate::data::data().camp.fence.pays as u32 / 100;
        (worth > 0).then_some((false, worth))
    }

    /// Values here are tenths of a silver. Take coins first, then small
    /// finds, making change for the last indivisible piece. The crew's
    /// haul is in whole silver, so the looter always gets the odd copper.
    fn split_finds(&mut self, tomb: StructureId, first: usize, share: u32) -> (u32, u32) {
        let mut lots: Vec<_> = (first..self.items.len())
            .filter_map(|n| {
                let id = ItemId(n as u32);
                let (coin, worth) = self.compact_lot(tomb, id)?;
                Some((!coin, worth, id))
            })
            .collect();
        lots.sort_unstable();
        let total: u32 = lots.iter().map(|(_, worth, _)| worth).sum();
        let theirs = (u64::from(total) * u64::from(100 - share) / 1000 * 10) as u32;
        let mut left = theirs;
        for (_, worth, id) in lots {
            if left == 0 {
                break;
            }
            self.destroy_item(id);
            if worth > left {
                let change = worth - left;
                let mut coins = loot::coins((change / 10) as i32);
                if !change.is_multiple_of(10) {
                    coins.push(Find {
                        make: Some(Make::Copper),
                        count: change % 10,
                        ..Find::plain(ItemKind::Coins)
                    });
                }
                self.stock(tomb, coins);
                break;
            }
            left -= worth;
        }
        (total - theirs, theirs)
    }

    fn divide_burial(&mut self, deal: Terms, first: usize, events: &mut Vec<Event>) {
        let g = deal.gang;
        let (ours, theirs) = self.split_finds(deal.tomb, first, deal.share);
        let gang = &mut self.gangs[g];
        gang.goal = None;
        gang.work = 0;
        gang.stuck = 0;
        gang.told = false;
        gang.haul += theirs / 10;
        let (line, story) = if ours + theirs == 0 {
            (&WORDS.nothing, &WORDS.bare)
        } else {
            (&WORDS.divided, &WORDS.report)
        };
        let words = |s: &str| {
            self.compact_words(deal, s)
                .replace("{ours}", &crate::camp::silver(ours))
                .replace("{theirs}", &crate::camp::silver(theirs))
        };
        events.push(Event::Message(words(line)));
        self.record_joint_raid(words(story));
        self.remember_crew(g, RULES.kept, events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faction::{Mood, WORK_TURNS};
    use crate::loot::{Burial, Lying, Rank};
    use crate::{Action, Background, GridPos, StructureKind};

    fn hall() -> (World, usize, StructureId) {
        let rows = [
            "####################",
            "#..................#",
            "#...@..............#",
            "#..................#",
            "####################",
        ];
        let mut w = World::from_rows(&rows, Background::Thief, 19);
        let at = w.player().pos;
        let tomb = w.spawn_structure(StructureKind::Coffin, at.offset(1, 0));
        let mut burial = Burial::new(Rank::Noble, 2, TombState::SealedDry);
        burial.lying = Some(Lying::Quiet);
        w.bury(tomb, burial);
        let g = w.spawn_gang(at.offset(2, 0), 3).unwrap();
        w.gangs[g].goal = Some(tomb);
        w.gangs[g].standing = Standing::Truce;
        w.gangs[g].mood = Some(Mood::Wary);
        w.talking = Some(g);
        w.refresh_sight();
        (w, g, tomb)
    }

    #[test]
    fn both_cuts_preserve_the_old_replies_and_a_stale_offer_cannot_bind_another_tomb() {
        let (mut w, g, tomb) = hall();
        let before = w.play_rng.clone();
        let rows = w.parley_offers();
        assert_eq!(rows.first().unwrap().approach, Approach::News);
        assert_eq!(rows.last().unwrap().approach, Approach::Leave);
        for choice in [
            Approach::Compact(g, tomb),
            Approach::BargainCompact(g, tomb),
        ] {
            let offer = rows.iter().find(|row| row.approach == choice).unwrap();
            assert!(offer.live && !offer.label.contains('{') && !offer.note.contains('{'));
        }
        let next = w.spawn_structure(StructureKind::Coffin, GridPos::new(1, 8, 2));
        w.bury(next, Burial::new(Rank::Freeholder, 1, TombState::Damp));
        w.gangs[g].goal = Some(next);
        assert_eq!(
            w.player_parley(Approach::BargainCompact(g, tomb), &mut Vec::new()),
            0
        );
        assert!(!w.compact_with(g));
        assert_eq!(before, w.play_rng);
        for standing in [
            Standing::Unmet,
            Standing::Parley,
            Standing::Routed,
            Standing::Foes,
        ] {
            w.gangs[g].standing = standing;
            assert!(w.compact_offers(g).is_empty());
        }
        w.gangs[g].standing = Standing::Friends;
        assert_eq!(w.compact_offers(g).len(), 2);
        w.gangs[g].band = Band::Cult;
        assert!(w.compact_offers(g).is_empty());
    }

    #[test]
    fn a_cold_crew_still_honours_the_safe_cut_and_remembers_the_joint_lift() {
        let (mut w, g, tomb) = hall();
        let r = w.new_rival().unwrap();
        w.bind_crew(g, Some(r));
        w.remember_crew(g, -1, &mut Vec::new());
        assert_eq!(w.crew_regard(g), -1);
        assert_eq!(
            w.compact_modifiers(g),
            vec![Modifier::new(&WORDS.regard, -1)]
        );
        assert_eq!(w.compact_offers(g).len(), 2);
        let trap = w.attach_trap(crate::trap::TrapKind::Crossbow, tomb, 1);
        w.make_compact(g, false, &mut Vec::new());
        assert_eq!(w.crews.compact.active.unwrap().share, RULES.share);
        assert!(w.compact_plunder(g, tomb, &mut Vec::new()));
        assert!(w.traps()[trap].sprung);
        assert_eq!(w.crew_regard(g), -1 + i32::from(RULES.kept));
        assert_eq!(w.completed_rival_digs(), 1);
    }

    #[test]
    fn better_and_worse_cuts_are_both_binding() {
        let (w, g, tomb) = hall();
        let mut outcomes = [false; 2];
        for seed in 0..80 {
            let mut game = w.clone();
            game.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            let spent = game.player_parley(Approach::BargainCompact(g, tomb), &mut events);
            assert_eq!(spent, crate::faction::TALK_COST);
            let success = events
                .iter()
                .find_map(|e| match e {
                    Event::Check(roll) if roll.skill == Skill::Bargain => Some(roll.success),
                    _ => None,
                })
                .unwrap();
            outcomes[success as usize] = true;
            let agreed = game.crews.compact.active.unwrap().share;
            assert_eq!(agreed, if success { RULES.won } else { RULES.lost });
            game.talking = Some(g);
            assert!(game.compact_offers(g).is_empty());
            assert_eq!(
                game.player_parley(Approach::Compact(g, tomb), &mut events),
                0
            );
            assert_eq!(game.crews.compact.active.unwrap().share, agreed);
            if outcomes == [true, true] {
                break;
            }
        }
        assert_eq!(outcomes, [true, true]);
    }

    #[test]
    fn the_saved_deal_opens_one_lid_faster_and_never_takes_from_a_full_pack() {
        let (mut w, g, tomb) = hall();
        for c in w.carried_storages() {
            while w
                .spawn_item(ItemKind::Bandage, ItemLocation::Container(c))
                .is_some()
            {}
        }
        let packed = w.carried_items();
        let note = Mark {
            pos: w.structure(tomb).pos,
            text: "my way home".to_owned(),
            chalk: false,
        };
        w.marks.push(note);
        let previous = w.marks().to_vec();
        w.perform(Action::Parley(Approach::Compact(g, tomb)));
        assert!(w.compact_with(g));
        assert_eq!(w.marks().len(), previous.len() + 1);
        assert!(w.marks().iter().any(|m| m.pos == w.structure(tomb).pos));
        assert!(w
            .compact_caption(g)
            .unwrap()
            .contains(&format!("{}%", RULES.share)));
        assert_eq!(w.compact_help(g, tomb), RULES.extra_work);
        let bytes = postcard::to_allocvec(&w).unwrap();
        let mut other: World = postcard::from_bytes(&bytes).unwrap();
        let mut elapsed = 0;
        while w.compact_with(g) && elapsed < WORK_TURNS {
            assert_eq!(w.perform(Action::Wait), other.perform(Action::Wait));
            elapsed += 1;
        }
        assert!(elapsed < WORK_TURNS);
        assert_eq!(w.marks(), previous);
        assert_eq!(w.structure(tomb).state, OpenState::Open);
        assert!(w.structure(tomb).burial.is_none());
        assert!(w.gangs[g].goal.is_none());
        assert_eq!(w.gangs[g].haul, other.gangs[g].haul);
        assert_eq!(w.carried_items(), packed);
        assert_eq!(w.completed_rival_digs(), 1);
        let loot = w.items.clone();
        w.plunder(g, tomb, &mut Vec::new());
        assert_eq!(loot, w.items);
        assert_eq!(w.completed_rival_digs(), 1);
    }

    #[test]
    fn shares_conserve_real_goods_and_change_without_claiming_old_or_protected_items() {
        let (mut w, _, tomb) = hall();
        let chest = ItemLocation::Container(w.structure(tomb).container.unwrap());
        let spot = ItemLocation::Ground(w.structure(tomb).pos);
        let old = w.spawn_item(ItemKind::Torc, chest).unwrap();
        let dropped = w.spawn_item(ItemKind::Ring, spot).unwrap();
        let first = w.items.len();
        let mask = w.spawn_item(ItemKind::BurialMask, chest).unwrap();
        let rare = w.spawn_item(ItemKind::Ring, chest).unwrap();
        w.items[rare.0 as usize].notable = true;
        let gem = w.spawn_item(ItemKind::Gem, chest).unwrap();
        w.items[gem.0 as usize].identified = false;
        let ring = w.spawn_item(ItemKind::Torc, spot).unwrap();
        let coin = w
            .put(
                Find {
                    count: 43,
                    make: Some(Make::Silver),
                    ..Find::plain(ItemKind::Coins)
                },
                chest,
            )
            .unwrap();
        let balance = |game: &World| {
            (first..game.items.len())
                .filter_map(|n| game.compact_lot(tomb, ItemId(n as u32)).map(|(_, v)| v))
                .sum::<u32>()
        };
        let worth = balance(&w);
        assert_eq!(worth, 430 + w.compact_lot(tomb, ring).unwrap().1);
        let (ours, theirs) = w.split_finds(tomb, first, RULES.share);
        assert_eq!(ours + theirs, worth);
        assert_eq!(ours, balance(&w));
        assert_eq!(theirs, worth * (100 - RULES.share) / 1000 * 10);
        assert!(theirs > 0 && ours > 0);
        assert_eq!(w.item(coin).location, ItemLocation::Gone);
        for id in [mask, rare, gem, old] {
            assert_eq!(w.item(id).location, chest);
        }
        assert_eq!(w.item(dropped).location, spot);
    }

    #[test]
    fn the_looter_can_lift_too_but_opening_before_the_crew_arrives_breaks_the_deal() {
        let (mut w, g, tomb) = hall();
        w.make_compact(g, false, &mut Vec::new());
        let mut alone = w.clone();
        let leader = alone.gangs[g].leader;
        alone.actor_mut(leader).pos = GridPos::new(1, 9, 2);
        assert_eq!(alone.compact_help(g, tomb), 0);
        let mut events = Vec::new();
        alone.unseal(tomb, &mut events, true);
        assert!(!alone.compact_with(g));
        assert_eq!(alone.completed_rival_digs(), 0);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(s) if s.contains("broken"))));
        w.unseal(tomb, &mut Vec::new(), true);
        assert!(!w.compact_with(g));
        assert_eq!(w.completed_rival_digs(), 1);
        let haul = w.gangs[g].haul;
        w.unseal(tomb, &mut Vec::new(), true);
        assert_eq!(haul, w.gangs[g].haul);
        assert_eq!(w.completed_rival_digs(), 1);
    }

    #[test]
    fn missing_the_lift_or_breaking_the_truce_gives_no_joint_haul() {
        let (mut w, g, tomb) = hall();
        w.make_compact(g, false, &mut Vec::new());
        let mut away = w.clone();
        away.player_mut().pos = GridPos::new(1, 1, 2);
        let before = away.play_rng.clone();
        assert!(!away.compact_plunder(g, tomb, &mut Vec::new()));
        assert_eq!(before, away.play_rng);
        assert!(!away.compact_with(g));
        assert!(away.structure(tomb).burial.is_some());
        w.make_foes(g, &mut Vec::new());
        w.compact_settle(&mut Vec::new());
        assert!(!w.compact_with(g));
        assert!(w.structure(tomb).burial.is_some());
    }
}
