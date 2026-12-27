//! The first looter's ride to camp. Reading the conversation is free and
//! repeatable. Only the subsequent offer in camp can hire the guide.
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::{Background, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Beat {
    Ride,
    Camp,
    Pack,
    Country,
    Crossing,
    Cairns,
    Below,
    Arrival,
    Index,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    speech: String,
    tip: String,
    replies: Vec<(String, Option<Beat>)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    ride: String,
    camp: String,
    country: String,
    cairns: String,
    arrival: String,
    log: String,
    review: String,
    leave: String,
    controls: String,
    pages: BTreeMap<Beat, Page>,
}

static BOOK: LazyLock<Book> = LazyLock::new(|| {
    let source = crate::text::fill(include_str!("../../../data/text/cart.ron"));
    ron::from_str(&source).expect("data/text/cart.ron")
});

pub fn leave_label() -> &'static str {
    &BOOK.leave
}

pub fn controls() -> &'static str {
    &BOOK.controls
}

pub fn arrival_log(name: &str, background: &str, silver: u32) -> String {
    BOOK.log
        .replace("{silver}", &silver.to_string())
        .replace("{background}", background)
        .replace("{looter}", name)
}

impl World {
    /// Called only on arrival after creation, never on loading or succession.
    pub fn first_cart(&self) -> Option<Topic> {
        (self.region().is_some() && self.guide_waiting()).then_some(Topic::Cart(Beat::Ride))
    }

    /// The field guide keeps his page order. A traveller going alone can
    /// return to the three free lessons even after declining his services.
    pub fn review_lessons(&self) -> Option<Topic> {
        self.latest_lesson()
            .or_else(|| self.region().map(|_| Topic::Cart(Beat::Index)))
    }

    pub(crate) fn cart_page(&self, beat: Beat) -> Option<Dialogue> {
        use Beat::*;
        let first = &self.region()?.slots.first()?.name;
        let render = |s: &str| {
            s.replace("{field}", first)
                .replace("{looter}", &self.player().name)
        };
        let page = BOOK.pages.get(&beat)?;
        let place = match beat {
            Ride => &BOOK.ride,
            Camp | Pack => &BOOK.camp,
            Country | Crossing => &BOOK.country,
            Cairns | Below => &BOOK.cairns,
            Arrival => &BOOK.arrival,
            Index => &BOOK.review,
        };
        let names = crate::text::text();
        let (name, portrait) = match beat {
            Pack | Below => (
                names.term("cairn_noll"),
                Portrait::Looter(Some(Background::Gravedigger)),
            ),
            Crossing => (
                names.term("cairn_wren"),
                Portrait::Looter(Some(Background::Ranger)),
            ),
            _ => (crate::tutorial::title().0, Portrait::Guide(None)),
        };
        Some(Dialogue {
            name: name.into(),
            place: place.clone(),
            portrait,
            line: render(&page.speech),
            detail: render(&page.tip),
            replies: page
                .replies
                .iter()
                .map(|(words, to)| Reply {
                    words: render(words),
                    check: None,
                    next: to.map_or(Next::Leave, |p| Next::Page(Topic::Cart(p))),
                })
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{region::Region, tutorial::Choice, Action};

    fn new_looter() -> World {
        let b = Background::Thief;
        let mut world = World::new_practice(7, "Ansa", b.character(), Some(b));
        world.region = Some(Region::new(7));
        world.start_at_camp(30);
        world
    }

    #[test]
    fn the_cart_ride_has_three_lessons_and_never_hires_the_guide() {
        use Beat::*;
        let world = new_looter();
        let log = arrival_log(&world.player().name, "thief", 30);
        assert!(
            log.contains("Ansa, thief") && log.contains("30 silver") && !log.contains(['[', '{'])
        );
        let before = world.clone();
        let mut topic = world.first_cart();
        for beat in [Ride, Camp, Pack, Country, Crossing, Cairns, Below, Arrival] {
            assert_eq!(topic, Some(Topic::Cart(beat)));
            let (page, action) = world.opening_dialogue(&topic.unwrap()).unwrap();
            assert!(action.is_none());
            match beat {
                Ride => assert!(page.line.contains(&world.player().name)),
                Country => assert!(page.line.contains(&world.region().unwrap().slots[0].name)),
                Pack | Below => assert_eq!(page.name, crate::text::text().term("cairn_noll")),
                Crossing => assert_eq!(page.name, crate::text::text().term("cairn_wren")),
                _ => assert_eq!(page.name, crate::tutorial::title().0),
            }
            topic = match &page.replies[0].next {
                Next::Page(next) => Some(next.clone()),
                Next::Leave => None,
                _ => panic!("a ride cannot spend anything"),
            };
        }
        assert!(topic.is_none());
        assert!(world == before && world.guide_waiting());
        let (offer, first) = world.opening_dialogue(&Topic::GuideOffer).unwrap();
        assert!(
            first.is_some()
                && offer
                    .replies
                    .iter()
                    .any(|r| matches!(r.next, Next::Follow(_)))
        );
    }

    #[test]
    fn all_cart_choices_lead_somewhere_and_review_survives_refusal() {
        use Beat::*;
        let mut world = new_looter();
        world.perform(Action::AnswerGuide(Choice::Refuse));
        assert!(world.first_cart().is_none());
        let world: World = postcard::from_bytes(&postcard::to_allocvec(&world).unwrap()).unwrap();
        assert_eq!(world.review_lessons(), Some(Topic::Cart(Index)));
        let index = world.cart_page(Index).unwrap();
        assert_eq!(index.replies.len(), 3);
        for (r, chapter) in index.replies.iter().zip([Camp, Country, Cairns]) {
            assert!(r.next == Next::Page(Topic::Cart(chapter)));
        }
        for &beat in BOOK.pages.keys() {
            let d = world.cart_page(beat).unwrap();
            assert!((1..=3).contains(&d.replies.len()));
            assert!(!d.detail.is_empty() && !d.detail.contains('['));
            for s in [&d.line, &d.name, &d.place]
                .into_iter()
                .chain(d.replies.iter().map(|r| &r.words))
            {
                assert!(!s.is_empty() && !s.contains(['[', '{']), "{s}");
            }
            for r in d.replies {
                match r.next {
                    Next::Page(Topic::Cart(dest)) => assert!(world.cart_page(dest).is_some()),
                    Next::Leave => (),
                    _ => panic!("unexpected choice"),
                }
            }
        }
        assert!(world.funds() == 300 && !world.guide_waiting());
        let lone = World::new_practice(7, "Ansa", Background::Thief.character(), None);
        assert!(lone.first_cart().is_none() && lone.review_lessons().is_none());
    }
}
