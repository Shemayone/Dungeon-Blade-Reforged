//! First conversations. The page is a pure query. Only showing it records
//! the meeting, so inspecting an offer never uses up an introduction.
use crate::conversations::{Speaker, Subject};
use crate::dialogue::{Dialogue, Next, Reply, Topic};
use crate::{Action, Trader, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Contact {
    Visitor(Speaker),
    Crew(usize),
    Ghost(u32),
    Guide,
    Fighter,
    Guard,
}

impl Contact {
    fn from_topic(topic: &Topic) -> Option<Self> {
        Some(match topic {
            Topic::Visit(s, Subject::Welcome(_)) => Self::Visitor(*s),
            Topic::Greeting(_) => Self::Visitor(Speaker::Trader(Trader::Patron)),
            Topic::Ghost(id, crate::voices::Page::Welcome) => Self::Ghost(*id),
            Topic::Crew(g, _) => Self::Crew(*g),
            Topic::GuideOffer => Self::Guide,
            Topic::Fighter => Self::Fighter,
            _ => return None,
        })
    }

    fn topic(self) -> Topic {
        match self {
            Self::Visitor(Speaker::Trader(Trader::Patron)) => Topic::Greeting(String::new()),
            Self::Visitor(s) => Topic::Visit(s, Subject::Welcome(String::new())),
            Self::Ghost(id) => Topic::Ghost(id, crate::voices::Page::Welcome),
            Self::Crew(g) => Topic::Crew(g, String::new()),
            Self::Guide => Topic::GuideOffer,
            Self::Fighter => Topic::Fighter,
            Self::Guard => Topic::Summons,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Exchange {
    line: String,
    reply: String,
    follow: String,
}

type Book = BTreeMap<String, Exchange>;

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut book: Book = ron::from_str(include_str!("../../../data/text/meetings.ron"))
            .expect("data/text/meetings.ron");
        // A writer may have an unfinished file when starting a debug game.
        // Keep the compiled lines for any speakers missing from that draft.
        if cfg!(debug_assertions) {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../data/text/meetings.ron");
            if let Ok(draft) = std::fs::read_to_string(path) {
                match ron::from_str::<Book>(&draft) {
                    Ok(entries) => book.extend(entries),
                    Err(e) => eprintln!("Using built-in meetings. data/text/meetings.ron: {e}"),
                }
            }
        }
        for entry in book.values_mut() {
            for s in [&mut entry.line, &mut entry.reply, &mut entry.follow] {
                *s = crate::text::fill(s);
            }
        }
        book
    })
}

impl World {
    /// Scripts can be shared. Most walkers change names each visit, crews
    /// belong to one field and ghosts keep their serial across fields.
    fn meeting_key(&self, who: Contact) -> Option<(&'static str, String)> {
        use Contact::*;
        let common = |key: &'static str| (key, key.to_string());
        Some(match who {
            Guide => common("radnar"),
            Guard => return None, // The buyer's summons is recorded in the world journal.
            Fighter => common("varashi"),
            Visitor(Speaker::Trader(t)) => common(&t.person().id),
            Visitor(Speaker::Sentry(false)) => common("outer_guard"),
            Visitor(Speaker::Sentry(true)) => common("inner_guard"),
            Visitor(Speaker::Retired(i)) => ("retired", format!("retired/{i}")),
            Visitor(Speaker::Bench(p)) => match self.camp_tile(p)? {
                '%' => common("bench"),
                '~' => ("rival", format!("rival/{}", self.seated_rival()?.name)),
                _ => return None,
            },
            Visitor(Speaker::Walker(p)) => {
                let w = self.walkers().into_iter().find(|w| w.pos == p)?;
                if self.starter_field() {
                    if let Some(member) = crate::wanderers::first_field_member(w.route) {
                        return Some(("walker", format!("cairns/regular/{member}")));
                    }
                }
                ("walker", format!("walker/{}/{}", self.camp.visit, w.route))
            }
            Crew(g) => ("crew", format!("crew/{}/{g}", self.here_slot())),
            Ghost(id) => (
                match self.whisperer_era()? {
                    crate::voices::Era::Hesk => "hesk",
                    crate::voices::Era::Bronze => "bronze",
                    crate::voices::Era::Lost => "lost",
                },
                format!("ghost/{id}"),
            ),
        })
    }

    pub(crate) fn remember_meeting(&mut self, who: Contact) {
        // Recheck identity and proximity at the time of the recorded action.
        if self.dialogue(&who.topic()).is_some() {
            if who == Contact::Guard {
                self.lore.journal.push("guard_message".into());
            } else if let Some((_, id)) = self.meeting_key(who) {
                self.meetings.met.insert(id);
            }
        }
    }

    pub fn opening_dialogue(&self, topic: &Topic) -> Option<(Dialogue, Option<Action>)> {
        let mut page = self.dialogue(topic)?;
        if matches!(topic, Topic::Summons) {
            return Some((page, Some(Action::Meet(Contact::Guard))));
        }
        let Some(who) = Contact::from_topic(topic) else {
            return Some((page, None));
        };
        let (script, id) = self.meeting_key(who)?;
        if self.meetings.met.contains(&id) {
            return Some((page, None));
        }
        let entry = &book()[script];
        let (greet, named) = match who {
            Contact::Visitor(Speaker::Walker(p)) => {
                let walker = self.walkers().into_iter().find(|w| w.pos == p)?;
                let own = self.walker_manner(&walker);
                (own.greet.clone(), own.named.as_str())
            }
            // The leader has already opened by mood and temperament.
            Contact::Crew(_) => (
                page.line.clone(),
                self.basic_temper(&page.name).named.as_str(),
            ),
            _ => (String::new(), ""),
        };
        let render = |s: &str| {
            s.replace("{greet}", &greet)
                .replace("{named}", named)
                .replace("{name}", &page.name)
                .replace(
                    "{fee}",
                    &crate::data::data().camp.tutorial_silver.to_string(),
                )
                .replace("{looter}", &self.player().name)
        };
        let mut opening = render(&entry.line);
        // Keep the buyer's errand, the news at a table
        // and what a customer says while ordering a drink.
        if matches!(
            topic,
            Topic::Greeting(_) | Topic::Visit(Speaker::Bench(_), _)
        ) || matches!(who, Contact::Visitor(Speaker::Walker(p)) if self.walkers().iter().any(|w| w.pos == p && w.activity != crate::camp_walkers::Activity::Walking))
        {
            opening.push(' ');
            opening.push_str(&page.line);
        }
        page.line = opening;
        let follow = Reply {
            words: render(&entry.reply),
            check: None,
            next: Next::Follow(render(&entry.follow)),
        };
        let end = page.replies.len();
        let before_leave = page.replies.last().is_some_and(|r| {
            matches!(
                &r.next,
                Next::Leave
                    | Next::Parley(crate::ParleyOffer {
                        approach: crate::Approach::Leave,
                        ..
                    })
            )
        });
        page.replies.insert(end - usize::from(before_leave), follow);
        Some((page, Some(Action::Meet(who))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Background, StructureKind};

    #[test]
    fn every_kind_of_speaker_has_a_complete_introduction() {
        let source: Book = ron::from_str(include_str!("../../../data/text/meetings.ron")).unwrap();
        let all = Trader::ALL
            .into_iter()
            .map(|t| t.person().id.as_str())
            .chain([
                "radnar",
                "varashi",
                "retired",
                "bench",
                "rival",
                "walker",
                "crew",
                "hesk",
                "bronze",
                "lost",
                "outer_guard",
                "inner_guard",
            ]);
        for key in all {
            assert!(source.contains_key(key), "missing introduction for {key}");
            let item = &book()[key];
            for text in [&item.line, &item.reply, &item.follow] {
                assert!(
                    !text.trim().is_empty() && !text.contains('['),
                    "{key}: {text}"
                );
                let filled = text
                    .replace("{greet}", "Well met.")
                    .replace("{named}", "Good.")
                    .replace("{looter}", "Ada")
                    .replace("{name}", "Ash")
                    .replace("{fee}", "10");
                assert!(!filled.contains(['{', '}']), "{key}: {text}");
            }
        }
    }

    #[test]
    fn meeting_a_trader_is_free_replays_and_survives_reload() {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.start_at_camp(30);
        let who = Contact::Visitor(Speaker::Trader(Trader::Smith));
        let topic = who.topic();
        w.perform(Action::Meet(who));
        assert!(w.meetings.met.is_empty());
        let pos = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Smith))
            .unwrap()
            .1
            .pos;
        w.player_mut().pos = pos.offset(0, 1);
        w.refresh_sight();
        let (page, action) = w.opening_dialogue(&topic).unwrap();
        assert!(page
            .replies
            .iter()
            .any(|r| matches!(r.next, Next::Follow(_))));
        assert_eq!(action, Some(Action::Meet(who)));
        assert_eq!(w.opening_dialogue(&topic).unwrap().1, action);
        let mut replay = crate::save::Replay::new(&w);
        replay.actions.push(action.unwrap());
        let turn = w.turn();
        assert!(w.perform(action.unwrap()).is_empty());
        assert_eq!(w.turn(), turn);
        assert_eq!(w, replay.run());
        let saved = postcard::to_allocvec(&w).unwrap();
        let w: World = postcard::from_bytes(&saved).unwrap();
        assert!(w.opening_dialogue(&topic).unwrap().1.is_none());
        assert_eq!(w.meetings.met.len(), 1);
    }
}
