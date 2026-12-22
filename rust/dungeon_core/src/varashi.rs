//! The half-orc at the hiring post. Her index on the roll, rather than a
//! translated name or a field-local actor number, identifies her on a trip.
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::talk::Who;
use crate::{Action, ActorId, Event, GridPos, Lot, Rating, Skill, Trade, Trader, World};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Choice {
    Hire,
    Train,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    introduce: String,
    title: String,
    greeting: String,
    hire: String,
    train: String,
    mastered: String,
    spent: String,
    combat: String,
    skills: String,
    contract: String,
    points: String,
    short: String,
    joined: String,
    trained: String,
    crowded: String,
    leave: String,
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/varashi.ron"));
        ron::from_str(&source).expect("data/text/varashi.ron")
    })
}

pub(crate) fn title() -> &'static str {
    &book().title
}

pub(crate) fn introduction() -> &'static str {
    &book().introduce
}

const TRADE: Trade = Trade::ManAtArms;
const MELEE: Rating = Rating::Skill(Skill::Melee);

pub(crate) fn stats() -> crate::combat::CreatureStats {
    crate::combat::CreatureStats {
        defence: crate::data::data().camp.varashi_defence,
        ..TRADE.def().stats
    }
}

impl World {
    pub fn is_varashi(&self, id: ActorId) -> bool {
        self.guests
            .fighter
            .is_some_and(|h| self.hire.hands[h].actor == Some(id))
    }

    pub(crate) fn fighter_available(&self) -> bool {
        self.at_camp()
            && !self.fighter_away()
            && self
                .guests
                .fighter
                .is_none_or(|h| self.hire.hands[h].lot == Lot::Roll)
    }

    /// The training ground is just south of the board. Yield to anything
    /// already on the ground, including the looter and the passing crowd.
    pub fn fighter_position(&self) -> Option<GridPos> {
        if !self.fighter_available() {
            return None;
        }
        self.post_spot(&[0, 1, -1])
    }

    /// The first free cell in a row just south of the hiring board.
    pub(crate) fn post_spot(&self, across: &[i32]) -> Option<GridPos> {
        let post = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Post)?;
        let base = GridPos::new(
            self.player().pos.level,
            post.x + post.size().0 / 2,
            post.y + post.size().1,
        );
        let walkers = self.camp_walkers();
        across.iter().map(|&dx| base.offset(dx, 0)).find(|&p| {
            self.is_passable(p)
                && self.actor_at(p).is_none()
                && !walkers.iter().any(|w| w.pos == p)
                && self
                    .current_level()
                    .cell(p.x, p.y)
                    .is_some_and(|c| !c.has_entities())
        })
    }

    pub(crate) fn fighter_near(&self) -> bool {
        self.fighter_available()
            && (self.person_in_reach(Trader::Hiring)
                || self.fighter_position().is_some_and(|p| self.beside(p)))
    }

    pub(crate) fn fighter_wage(&self) -> u32 {
        self.hand_wage(TRADE, self.guests.fighter)
    }

    /// A new contract starts at full health. On a trip read the actor
    /// afresh, as her local actor number can change between fields.
    fn fighter_stats(&self, actor: Option<ActorId>) -> [String; 2] {
        let t = book();
        let def = TRADE.def();
        let stats = stats();
        let taken = actor.map_or(0, |id| self.actor(id).hits_taken);
        let morale = self.hand_morale(TRADE.kind(), self.guests.fighter);
        [
            t.combat
                .replace("{left}", &stats.hits.saturating_sub(taken).to_string())
                .replace("{hits}", &stats.hits.to_string())
                .replace("{attack}", &format!("{:+}", stats.attack))
                .replace("{defence}", &stats.defence.to_string())
                .replace("{damage}", &stats.damage.to_string())
                .replace("{armour}", &stats.armour.to_string())
                .replace("{threshold}", &stats.threshold.to_string()),
            t.skills
                .replace("{morale}", &morale.to_string())
                .replace("{initiative}", &stats.initiative.to_string())
                .replace("{might}", &stats.might.to_string())
                .replace("{healing}", &def.healing.to_string()),
        ]
    }

    /// The orders footer has two lines to spare after the order itself.
    /// Keep the agreed wage even if today's price at the post has changed.
    pub(crate) fn fighter_orders(&self) -> Option<(usize, String)> {
        let h = self.guests.fighter?;
        let hand = &self.hire.hands[h];
        if hand.lot != Lot::Out {
            return None;
        }
        let [combat, skills] = self.fighter_stats(hand.actor);
        let share = self.hand_share(h);
        let terms = book()
            .contract
            .replace("{wage}", &crate::camp::silver(hand.wage))
            .replace("{share}", &share.to_string());
        Some((h, format!("{combat}\n{skills}  ·  {terms}")))
    }

    fn fighter_refusal(&self) -> Option<String> {
        // She already lives here, even before the post recruits other swords.
        crate::leads::parted(self)
            .or_else(|| self.contract_refusal(TRADE, false))
            .or_else(|| (self.funds() < self.fighter_wage()).then(|| book().short.clone()))
    }

    fn training_available(&self) -> bool {
        !self.camp.raised_skill
            && self
                .raise_cost(MELEE)
                .is_some_and(|cost| cost <= self.camp.points)
    }

    pub(crate) fn fighter_page(&self) -> Option<Dialogue> {
        if !self.fighter_near() {
            return None;
        }
        let t = book();
        let now = self.player().character.skill(Skill::Melee);
        let hire = t
            .hire
            .replace("{wage}", &crate::camp::silver(self.fighter_wage()))
            .replace("{share}", &TRADE.def().share.to_string());
        let refusal = self.fighter_refusal();
        let train = match self.raise_cost(MELEE) {
            None => t.mastered.clone(),
            Some(_) if self.camp.raised_skill => t.spent.clone(),
            Some(cost) => t
                .train
                .replace("{now}", &now.to_string())
                .replace("{next}", &(now + 1).to_string())
                .replace("{cost}", &cost.to_string()),
        };
        let row = |words, next| Reply {
            words,
            next,
            check: None,
        };
        let choice = |choice, live| {
            if live {
                Next::Act(Action::AskFighter(choice))
            } else {
                Next::Unavailable
            }
        };
        let [combat, skills] = self.fighter_stats(None);
        let points = t.points.replace("{points}", &self.camp.points.to_string());
        let mut detail = format!("{combat}  ·  {skills}\n{points}");
        if let Some(reason) = &refusal {
            detail.push(' ');
            detail.push_str(reason);
        }
        let mut replies = vec![
            row(hire, choice(Choice::Hire, refusal.is_none())),
            row(train, choice(Choice::Train, self.training_available())),
        ];
        replies.extend(self.talk_roots(Who::Fighter));
        replies.push(row(t.leave.clone(), Next::Leave));
        Some(Dialogue {
            name: crate::text::text().term("fighter").into(),
            place: t.title.clone(),
            portrait: Portrait::Fighter,
            line: self
                .talk_greeting(Who::Fighter)
                .map_or_else(|| t.greeting.clone(), str::to_string),
            replies,
            detail,
        })
    }

    pub(crate) fn ask_fighter(&mut self, choice: Choice, events: &mut Vec<Event>) -> u32 {
        if !self.fighter_near() {
            return 0;
        }
        let t = book();
        match choice {
            Choice::Hire if self.fighter_refusal().is_none() => {
                if !self.hire_fighter(self.fighter_wage(), events) {
                    events.push(Event::Message(t.crowded.clone()));
                    return 0;
                }
                events.push(Event::Message(t.joined.clone()));
            }
            Choice::Train if self.training_available() => {
                let (_, now) = self.advance_rating(MELEE);
                self.fighter_knows();
                events.push(Event::Advanced);
                events.push(Event::Message(t.trained.replace("{now}", &now.to_string())));
            }
            _ => {
                events.push(Event::Dialogue(Topic::Fighter));
                return 0;
            }
        }
        (crate::data::data().camp.deal_turns * 100) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Background, Interaction, InteractionTarget};

    #[test]
    fn the_first_meeting_keeps_the_stats_and_the_reason_for_refusal() {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.start_at_camp(0);
        w.player_mut().pos = w.fighter_position().unwrap().offset(0, 1);
        w.refresh_sight();
        let (page, meeting) = w.opening_dialogue(&Topic::Fighter).unwrap();
        assert!(meeting.is_some());
        assert!(matches!(page.replies[0].next, Next::Unavailable));
        assert!(page.replies[0].words.contains("25 silver a day and 10%"));
        assert!(page.detail.contains(&book().short));
        assert!(page.detail.contains("development points"));
        assert_eq!(page.detail.lines().count(), 2);
        for stat in [
            "Hits 3/3",
            "Attack +6",
            "Defence 15",
            "Damage 5",
            "Armour 1",
            "Threshold 7",
            "Morale 8",
            "Initiative 7",
            "Might 6",
            "Healing 1",
        ] {
            assert!(
                page.detail.contains(stat),
                "{stat} missing from {}",
                page.detail
            );
        }
    }

    #[test]
    fn orders_show_remaining_hits_proven_morale_and_the_agreed_price() {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.start_at_camp(50);
        w.player_mut().pos = w.fighter_position().unwrap().offset(0, 1);
        w.refresh_sight();
        w.perform(Action::AskFighter(Choice::Hire));
        let h = w.guests.fighter.unwrap();
        let id = w.hire.hands[h].actor.unwrap();
        assert!(w.order_rows()[0].note.contains("Hits 3/3"));
        assert!(w.order_rows()[0].note.contains("Defence 15"));
        w.actor_mut(id).hits_taken = 1;
        w.hire.hands[h].trips = crate::data::data().camp.hired.proven;
        assert!(w.fighter_wage() < w.hire.hands[h].wage);
        let rows = w.order_rows();
        assert!(!rows.is_empty());
        for row in rows {
            assert!(row.note.lines().count() <= 3);
            for value in ["Hits 2/3", "Morale 9", "25 silver a day", "10% share"] {
                assert!(
                    row.note.contains(value),
                    "{value} missing from {}",
                    row.note
                );
            }
        }
        let events = w.perform(Action::Order(h as u8, crate::Order::Follow));
        assert!(events.contains(&Event::Message("They are doing that now.".into())));
    }

    #[test]
    fn blows_against_the_fighter_use_her_own_defence() {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.start_at_camp(50);
        w.player_mut().pos = w.fighter_position().unwrap().offset(0, 1);
        w.refresh_sight();
        w.perform(Action::AskFighter(Choice::Hire));
        let h = w.guests.fighter.unwrap();
        let at = w.actor(w.hire.hands[h].actor.unwrap()).pos;
        let foe = crate::Dir8::ALL
            .into_iter()
            .find_map(|dir| {
                let (x, y) = dir.delta();
                w.spawn_actor(crate::ActorKind::ManAtArms, at.offset(x, y))
            })
            .unwrap();
        assert_eq!(w.combat_stats(foe).unwrap().defence, 12);
        let mut events = Vec::new();
        w.creature_strikes_hand(foe, h, &mut events);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Attack(roll) if roll.defence == 15)));
    }

    #[test]
    fn training_is_local_and_spends_one_discounted_skill_raise() {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.start_at_camp(30);
        let train = Action::AskFighter(Choice::Train);
        w.camp.lessons.push(Skill::Melee);
        let cost = w.raise_cost(MELEE).unwrap();
        let before = w.player().character.skill(Skill::Melee);
        w.camp.points = 100;
        assert!(w.perform(train).is_empty());
        let p = w.fighter_position().unwrap();
        w.player_mut().pos = p.offset(0, 1);
        w.refresh_sight();
        assert_eq!(
            w.default_interaction(p),
            Some((InteractionTarget::Walker(p), Interaction::Talk))
        );
        assert!(w.fighter_page().is_some());
        assert!(w.perform(train).contains(&Event::Advanced));
        assert!(!w.perform(train).contains(&Event::Advanced));
        assert_eq!(w.camp.points, 100 - cost);
        assert_eq!(w.player().character.skill(Skill::Melee), before + 1);
        assert!(w.camp.raised_skill && !w.camp.lessons.contains(&Skill::Melee));
    }

    #[test]
    fn a_named_fighter_can_be_rehired_but_not_duplicated() {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.start_at_camp(0);
        let hire = Action::AskFighter(Choice::Hire);
        w.player_mut().pos = w.fighter_position().unwrap().offset(0, 1);
        w.refresh_sight();
        w.perform(hire);
        assert!(w.hands_out().is_empty());
        w.earn(1000, &mut vec![]);
        let wage = w.fighter_wage();
        w.perform(hire);
        w.perform(hire);
        assert_eq!(w.funds(), 1000 - wage);
        assert_eq!(w.hands_out(), [0]);
        assert!(w.fighter_position().is_none());
        assert!(w.is_varashi(w.hire.hands[0].actor.unwrap()));
        w.player_mut().pos = w.camp.gate.unwrap();
        w.perform(Action::TakeWay(0));
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert!(w.is_varashi(w.hire.hands[0].actor.unwrap()));
        w.perform(Action::TakeWay(0));
        assert_eq!(w.hire.hands[0].lot, Lot::Roll);
        w.player_mut().pos = w.fighter_position().unwrap().offset(0, 1);
        w.refresh_sight();
        w.perform(hire);
        assert_eq!(w.hands_out(), [0]);
        assert_eq!(w.hire.hands.len(), 1);
    }
}
