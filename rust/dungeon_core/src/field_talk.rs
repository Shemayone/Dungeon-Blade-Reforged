//! The regulars on the first cairn field call out to a passing looter.
//! A proposal is a query. Its reply must still match the person and the
//! object, even after a load or a change of shift.
use crate::camp_walkers::Activity;
use crate::conversations::{Speaker, Subject};
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::{
    check, Action, CampWalker, Difficulty, Event, Find, ItemId, ItemKind, Skill, StructureId, World,
};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Answer {
    Help(StructureId),
    Give(ItemId),
    Stand(ItemId),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    rich: u32,
    stand: Difficulty,
    dread: i32,
    turns: u32,
    work: u32,
    reward: ItemKind,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    ask: String,
    help: String,
    work: String,
    paid: String,
    challenge: String,
    threat: String,
    yield_item: String,
    stand: String,
    taken: String,
    won: String,
    shaken: String,
    leave: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    crate::country::load(
        "data/field_talk.ron",
        include_str!("../../../data/field_talk.ron"),
        |s| {
            let r: Rules = ron::from_str(s).map_err(|e| e.to_string())?;
            if r.rich == 0
                || r.dread <= 0
                || r.work == 0
                || r.turns == 0
                || r.turns.checked_mul(crate::action::cost::STEP).is_none()
                || r.reward.category() != crate::ItemCategory::Loot
                || r.reward.is_artifact()
            {
                return Err("Invalid first field bargain".into());
            }
            Ok(r)
        },
    )
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    crate::country::load(
        "data/text/field_talk.ron",
        include_str!("../../../data/text/field_talk.ron"),
        |s| ron::from_str(s).map_err(|e| e.to_string()),
    )
});

#[derive(Clone, Copy)]
enum Proposal {
    Work(StructureId),
    Threat(ItemId),
}

impl Proposal {
    // Both members share one offer for the same seal. A second passer-by
    // cannot shake the looter down again on the same trip.
    fn key(self, visit: u32) -> String {
        match self {
            Self::Work(id) => format!("cairns/door/{}", id.0),
            Self::Threat(_) => format!("cairns/demand/{visit}"),
        }
    }
}

impl World {
    /// Count only saleable grave goods, and ask for one modest piece.
    fn demanded_piece(&self) -> Option<ItemId> {
        let mut value = 0u64;
        let mut piece = None;
        for id in self.carried_items() {
            let item = self.item(id);
            if !self.burglar_loot(id)
                || item.notable
                || item.kind.is_artifact()
                || item.kind == ItemKind::BurialMask
            {
                continue;
            }
            let worth = item.value();
            value += u64::from(worth);
            let unit = worth / item.count.max(1);
            if unit > 0 && piece.is_none_or(|(price, _)| unit < price) {
                piece = Some((unit, id));
            }
        }
        piece
            .filter(|_| value >= u64::from(RULES.rich) * 10)
            .map(|(_, id)| id)
    }

    fn proposal(&self, w: CampWalker) -> Option<Proposal> {
        if !self.starter_field()
            || w.pos.level != crate::field::SURFACE
            || self.player().health.is_down()
            || self.mistform()
            || self.arcane().dizzy_until() > self.turn()
            || self.panic_left > 0
            || self.over.is_some()
            || self.task.is_some()
            || self.hunter_in_view().is_some()
        {
            return None;
        }
        let offer = match w.activity {
            Activity::Unearth | Activity::Break | Activity::Carry => {
                let id = self.walker_seal(w.route)?;
                let door = self.structure(id);
                if door.work_total.saturating_sub(door.work_done) < 2 {
                    return None;
                }
                Proposal::Work(id)
            }
            Activity::Walking | Activity::Probe | Activity::Dig
                if self.walker_seal(w.route).is_none() =>
            {
                Proposal::Threat(self.demanded_piece()?)
            }
            _ => return None,
        };
        (!self.meetings.met.contains(&offer.key(self.camp.visit))).then_some(offer)
    }

    /// The walker can be asked again after closing the page, but will not
    /// interrupt travel twice. Only consider people the looter could talk to.
    pub(crate) fn field_hail(&mut self, events: &mut Vec<Event>) {
        if self.player().pos.level != crate::field::SURFACE
            || self.talking.is_some()
            || events.iter().any(|e| {
                matches!(
                    e,
                    Event::Dialogue(_)
                        | Event::Parley
                        | Event::Ending
                        | Event::Attack(_)
                        | Event::Spotted(_)
                )
            })
        {
            return;
        }
        for w in self.walkers() {
            if !self.beside(w.pos) {
                continue;
            }
            let Some(offer) = self.proposal(w) else {
                continue;
            };
            let key = format!("called/{}", offer.key(self.camp.visit));
            if self.meetings.met.insert(key) {
                self.stop_travel(events);
                events.push(Event::Dialogue(Topic::Visit(
                    Speaker::Walker(w.pos),
                    Subject::Proposal(w.route),
                )));
                break;
            }
        }
    }

    pub(crate) fn proposal_question(&self, w: CampWalker) -> Option<&'static str> {
        Some(match self.proposal(w)? {
            Proposal::Work(_) => &WORDS.ask,
            Proposal::Threat(_) => &WORDS.challenge,
        })
    }

    pub(crate) fn proposal_page(&self, w: CampWalker) -> Option<Dialogue> {
        let words = &*WORDS;
        let act = |a| Next::Act(Action::AnswerWalker(w.route, a));
        let reply = |words, next| Reply {
            words,
            next,
            check: None,
        };
        let mut replies = Vec::new();
        let line = match self.proposal(w)? {
            Proposal::Work(id) => {
                let render = |s: &str| {
                    s.replace("{turns}", &RULES.turns.to_string())
                        .replace("{reward}", RULES.reward.name())
                };
                replies.push(reply(render(&words.work), act(Answer::Help(id))));
                replies.push(reply(words.leave.clone(), Next::Leave));
                render(&words.help)
            }
            Proposal::Threat(id) => {
                let item = self.demand_name(id);
                replies.push(Reply {
                    words: words.stand.replace("{dread}", &RULES.dread.to_string()),
                    check: Some(self.deal_preview(Skill::Guts, RULES.stand)),
                    next: act(Answer::Stand(id)),
                });
                replies.push(reply(
                    words.yield_item.replace("{item}", &item),
                    act(Answer::Give(id)),
                ));
                words.threat.replace("{item}", &item)
            }
        };
        Some(Dialogue {
            name: self.walker_name(w.route),
            place: w.background.name().into(),
            portrait: Portrait::Looter(Some(w.background)),
            line,
            detail: String::new(),
            replies,
        })
    }

    fn demand_name(&self, id: ItemId) -> String {
        let mut item = self.item(id).clone();
        item.count = 1;
        item.display_name()
    }

    pub(crate) fn answer_walker(
        &mut self,
        route: usize,
        answer: Answer,
        events: &mut Vec<Event>,
    ) -> u32 {
        let offer = self
            .walkers()
            .into_iter()
            .find(|w| w.route == route && self.beside(w.pos))
            .and_then(|w| self.proposal(w));
        let Some(offer) = offer else {
            events.push(Event::Blocked);
            return 0;
        };
        let words = &*WORDS;
        let (line, spent) = match (offer, answer) {
            (Proposal::Work(door), Answer::Help(id)) if door == id => {
                if self.hand(Find::plain(RULES.reward), events).is_none() {
                    events.push(Event::Blocked);
                    return 0;
                }
                // Leave the last stroke and the actual opening to the pair's
                // normal work routine, including its message and sight update.
                let seal = &mut self.structures[id.0 as usize];
                seal.work_done = seal
                    .work_done
                    .saturating_add(RULES.work)
                    .min(seal.work_total - 1);
                self.toiling = true;
                self.crew_hauling(route);
                (
                    words.paid.replace("{reward}", RULES.reward.name()),
                    RULES.turns * crate::action::cost::STEP,
                )
            }
            (Proposal::Threat(piece), Answer::Give(id)) if piece == id => {
                let name = self.demand_name(id);
                if self.item(id).count > 1 {
                    self.items[id.0 as usize].count -= 1;
                } else {
                    self.destroy_item(id);
                }
                (words.taken.replace("{item}", &name), 0)
            }
            (Proposal::Threat(piece), Answer::Stand(id)) if piece == id => {
                let mods = self.dialogue_modifiers();
                let c = self.player().character.clone();
                let roll = check::check(&mut self.play_rng, &c, Skill::Guts, RULES.stand, mods);
                let won = roll.success;
                events.push(Event::Check(roll));
                if !won {
                    self.add_dread(RULES.dread, events);
                }
                (if won { &words.won } else { &words.shaken }.clone(), 0)
            }
            _ => {
                events.push(Event::Blocked);
                return 0;
            }
        };
        self.meetings.met.insert(offer.key(self.camp.visit));
        events.push(Event::Message(
            line.replace("{name}", &self.walker_name(route)),
        ));
        spent
    }

    /// Give the smoke looter ordinary saleable finds, or report only the
    /// things actually carried after answering the walker.
    pub fn qa_field_goods(&mut self, rich: bool) -> String {
        if rich {
            for kind in [ItemKind::IvoryComb, ItemKind::BronzeMirror] {
                self.hand(Find::plain(kind), &mut Vec::new());
            }
        }
        self.carried_items()
            .iter()
            .map(|&id| self.item(id).kind.name())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Background, ItemLocation};

    fn field() -> World {
        let bg = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        w.no_wandering = true;
        w
    }

    fn by_trail() -> World {
        let mut w = field();
        let post = w.walkers()[0];
        w.player_mut().pos = post.pos.offset(0, 1);
        w.refresh_sight();
        w
    }

    fn hail(w: &mut World) -> Topic {
        let events = w.perform(Action::Wait);
        events
            .into_iter()
            .find_map(|e| match e {
                Event::Dialogue(t @ Topic::Visit(_, Subject::Proposal(_))) => Some(t),
                _ => None,
            })
            .expect("a proposal after a step or wait")
    }

    fn act(page: &Dialogue, n: usize) -> Action {
        let Next::Act(a) = page.replies[n].next else {
            panic!("no action")
        };
        a
    }

    fn blocked(w: &mut World, a: Action) {
        let before = w.turn();
        assert!(w.perform(a).contains(&Event::Blocked));
        assert_eq!(w.turn(), before);
    }

    #[test]
    fn only_a_rich_pack_invites_a_demand_and_only_the_named_item_changes_hands() {
        let mut w = by_trail();
        let mut events = Vec::new();
        w.earn(RULES.rich * 20, &mut events);
        let comb = w
            .hand(Find::plain(ItemKind::IvoryComb), &mut events)
            .unwrap();
        assert!(w.demanded_piece().is_none());
        let mask = w
            .hand(Find::plain(ItemKind::BurialMask), &mut events)
            .unwrap();
        assert!(w.demanded_piece().is_none());
        w.field_hail(&mut events);
        assert!(!events.iter().any(|e| matches!(e, Event::Dialogue(_))));
        let mirror = w
            .hand(Find::plain(ItemKind::BronzeMirror), &mut events)
            .unwrap();
        let topic = hail(&mut w);
        let page = w.dialogue(&topic).unwrap();
        assert_eq!(page.replies.len(), 2);
        let pay = act(&page, 1);
        let Action::AnswerWalker(route, Answer::Give(piece)) = pay else {
            panic!()
        };
        assert_eq!(piece, mirror);
        assert!(page.line.contains(&w.item(mirror).display_name()));
        assert_eq!(page.name, w.walker_name(route));
        let funds = w.funds();
        blocked(&mut w, Action::AnswerWalker(route, Answer::Give(comb)));
        blocked(
            &mut w,
            Action::AnswerWalker(route + 1, Answer::Give(mirror)),
        );
        let mut later = w.clone();
        later.camp.visit += 1;
        blocked(&mut later, pay);
        let mut gone = w.clone();
        gone.destroy_item(comb);
        blocked(&mut gone, pay);
        assert!(gone.carried_items().contains(&mirror));
        let mut away = w.clone();
        away.player_mut().pos = away.player().pos.offset(0, 6);
        away.refresh_sight();
        blocked(&mut away, pay);
        let mut calls = Vec::new();
        w.field_hail(&mut calls);
        assert!(calls.is_empty());
        let mut replay = crate::save::Replay::new(&w);
        replay.actions.push(pay);
        w.perform(pay);
        assert!(w == replay.run());
        assert_eq!(w.funds(), funds);
        assert!(!w.carried_items().contains(&mirror));
        assert!(w.carried_items().contains(&mask) && w.carried_items().contains(&comb));
        w.hand(Find::plain(ItemKind::BronzeMirror), &mut events)
            .unwrap();
        assert!(w.dialogue(&topic).is_none());
        blocked(&mut w, pay);
    }

    #[test]
    fn standing_firm_uses_the_shown_check_and_keeps_the_find() {
        let mut base = by_trail();
        base.qa_field_goods(true);
        let topic = hail(&mut base);
        let page = base.dialogue(&topic).unwrap();
        let preview = page.replies[0].check.as_ref().unwrap();
        let stand = act(&page, 0);
        let before = base.carried_items();
        let mut outcomes = [false; 2];
        for seed in 0..100 {
            let mut w = base.clone();
            w.play_rng = crate::rng::Rng::new(seed);
            let dread = w.player().dread;
            let events = w.perform(stand);
            let roll = events
                .iter()
                .find_map(|e| match e {
                    Event::Check(r) => Some(r),
                    _ => None,
                })
                .unwrap();
            assert_eq!(roll.skill, preview.skill);
            assert_eq!(roll.difficulty, Some(preview.difficulty));
            assert_eq!(w.carried_items(), before);
            assert_eq!(w.player().dread > dread, !roll.success);
            outcomes[usize::from(roll.success)] = true;
            blocked(&mut w, stand);
            if outcomes == [true, true] {
                break;
            }
        }
        assert_eq!(outcomes, [true, true]);
    }

    #[test]
    fn helping_a_pair_advances_the_real_door_and_pays_once_even_after_loading() {
        let mut w = field();
        w.qa_clock_to(300);
        let line = w.qa_wanderers("to open");
        assert!(line.contains("Carry "), "{line}");
        let topic = hail(&mut w);
        let page = w.dialogue(&topic).unwrap();
        let help = act(&page, 0);
        let Action::AnswerWalker(route, Answer::Help(door)) = help else {
            panic!()
        };
        let before = w.turn();
        let count = |w: &World| {
            w.items
                .iter()
                .filter(|i| {
                    i.kind == RULES.reward
                        && matches!(
                            i.location,
                            ItemLocation::Container(_) | ItemLocation::Ground(_)
                        )
                })
                .count()
        };
        let initial = count(&w);
        let progress = w.structure(door).work_done;
        blocked(
            &mut w,
            Action::AnswerWalker(route, Answer::Help(StructureId(u32::MAX))),
        );
        let mut open = w.clone();
        open.remove_structure(door);
        blocked(&mut open, help);
        assert_eq!(count(&open), initial);
        let mut replay = crate::save::Replay::new(&w);
        replay.actions.push(help);
        w.perform(help);
        assert!(w == replay.run());
        assert_eq!(w.turn(), before + u64::from(RULES.turns));
        assert!(w.structure(door).gone || w.structure(door).work_done >= progress + RULES.work);
        assert_eq!(count(&w), initial + 1);
        let mut loaded: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        blocked(&mut loaded, help);
        assert_eq!(count(&loaded), initial + 1);
        assert!(!loaded.walkers().into_iter().any(
            |walker| matches!(loaded.proposal(walker), Some(Proposal::Work(id)) if id == door)
        ));
    }
}
