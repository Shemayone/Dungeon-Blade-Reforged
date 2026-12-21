//! The half-orc at the hiring post. Her index on the roll, rather than a
//! translated name or a field-local actor number, identifies her on a trip.
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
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

pub(crate) fn introduction() -> &'static str {
    &book().introduce
}

const TRADE: Trade = Trade::ManAtArms;
const MELEE: Rating = Rating::Skill(Skill::Melee);

impl World {
    pub fn is_varashi(&self, id: ActorId) -> bool {
        self.guests
            .fighter
            .is_some_and(|h| self.hire.hands[h].actor == Some(id))
    }

    pub(crate) fn fighter_available(&self) -> bool {
        self.at_camp()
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
        [0, 1, -1]
            .into_iter()
            .map(|dx| base.offset(dx, 0))
            .find(|&p| {
                self.is_passable(p)
                    && self.actor_at(p).is_none()
                    && !walkers.iter().any(|w| w.pos == p)
                    && self
                        .current_level()
                        .cell(p.x, p.y)
                        .is_some_and(|c| !c.has_entities())
            })
    }

    fn fighter_near(&self) -> bool {
        self.fighter_available()
            && (self.person_in_reach(Trader::Hiring)
                || self.fighter_position().is_some_and(|p| self.beside(p)))
    }

    fn fighter_wage(&self) -> u32 {
        self.hand_wage(TRADE, self.guests.fighter)
    }

    fn fighter_refusal(&self) -> Option<String> {
        // She already lives here, even before the post recruits other swords.
        self.contract_refusal(TRADE, false)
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
        let mut detail = t.points.replace("{points}", &self.camp.points.to_string());
        if let Some(reason) = &refusal {
            detail.push(' ');
            detail.push_str(reason);
        }
        Some(Dialogue {
            name: crate::text::text().term("fighter").into(),
            place: t.title.clone(),
            portrait: Portrait::Fighter,
            line: t.greeting.clone(),
            replies: vec![
                row(hire, choice(Choice::Hire, refusal.is_none())),
                row(train, choice(Choice::Train, self.training_available())),
                row(t.leave.clone(), Next::Leave),
            ],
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
