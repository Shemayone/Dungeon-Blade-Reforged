//! How people without a fixed name talk. Burglars have three temperaments
//! for each class and everyone else has one of four. It follows from the
//! name and the world alone, so nothing is stored and nobody ever changes.
use crate::burglars::Partner;
use crate::faction::Band;
use crate::text::{Openings, Parley};
use crate::{Background, World};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

/// What someone says before a trade, a swap of rumours or the terms of
/// hire, and to an offer below their price.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DealWords {
    pub trade: String,
    pub gossip: String,
    pub hire: String,
    pub agreed: String,
    pub refused: String,
}

/// What a hired hand says underground.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FieldWords {
    pub hired: Vec<String>,
    pub afraid: Vec<String>,
    pub hurt: Vec<String>,
    pub flees: Vec<String>,
    pub content: Vec<String>,
}

/// One of the three temperaments of a class.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Stranger {
    #[allow(dead_code)] // For writers and the tests.
    pub name: String,
    pub greet: String,
    pub named: String,
    pub ask: String,
    pub answer: String,
    pub ahead: String,
    pub deal: DealWords,
    pub field: FieldWords,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScavengerWords {
    pub yields: Vec<String>,
    pub yields_with: Vec<String>,
    pub let_go: Vec<String>,
}

/// One of the four temperaments of people without a class.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Basic {
    #[allow(dead_code)] // For writers and the tests.
    pub name: String,
    pub named: String,
    pub hail: String,
    pub deal: DealWords,
    pub field: FieldWords,
    pub bench: String,
    pub rival: String,
    pub retired: String,
    crew: Voice,
    cult: Voice,
    pub scavenger: ScavengerWords,
}

/// The lines of a leader's own. An empty list keeps the shared ones.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Voice {
    wary: Vec<String>,
    greedy: Vec<String>,
    friendly: Vec<String>,
    desperate: Vec<String>,
    calmed: Vec<String>,
    soured: Vec<String>,
    paid: Vec<String>,
    cannot_pay: Vec<String>,
    haggled: Vec<String>,
    haggle_failed: Vec<String>,
    refused: Vec<String>,
    threatened_off: Vec<String>,
    threat_failed: Vec<String>,
    betrayed: Vec<String>,
    struck: Vec<String>,
    helped: Vec<String>,
    help_failed: Vec<String>,
    no_help: Vec<String>,
    news_goal: Vec<String>,
    news_done: Vec<String>,
    news_danger: Vec<String>,
    news_quiet: Vec<String>,
    farewell: Vec<String>,
    stand_aside: Vec<String>,
    walked_off: Vec<String>,
    yielded: Vec<String>,
    no_quarter: Vec<String>,
    stripped: Vec<String>,
}

impl Voice {
    fn over(&self, shared: &Parley) -> Parley {
        let own = |own: &Vec<String>, shared: &Vec<String>| {
            if own.is_empty() { shared } else { own }.clone()
        };
        Parley {
            open: Openings {
                wary: own(&self.wary, &shared.open.wary),
                greedy: own(&self.greedy, &shared.open.greedy),
                friendly: own(&self.friendly, &shared.open.friendly),
                desperate: own(&self.desperate, &shared.open.desperate),
                hostile: shared.open.hostile.clone(),
            },
            calmed: own(&self.calmed, &shared.calmed),
            soured: own(&self.soured, &shared.soured),
            paid: own(&self.paid, &shared.paid),
            cannot_pay: own(&self.cannot_pay, &shared.cannot_pay),
            haggled: own(&self.haggled, &shared.haggled),
            haggle_failed: own(&self.haggle_failed, &shared.haggle_failed),
            refused: own(&self.refused, &shared.refused),
            threatened_off: own(&self.threatened_off, &shared.threatened_off),
            threat_failed: own(&self.threat_failed, &shared.threat_failed),
            betrayed: own(&self.betrayed, &shared.betrayed),
            struck: own(&self.struck, &shared.struck),
            helped: own(&self.helped, &shared.helped),
            help_failed: own(&self.help_failed, &shared.help_failed),
            no_help: own(&self.no_help, &shared.no_help),
            news_goal: own(&self.news_goal, &shared.news_goal),
            news_done: own(&self.news_done, &shared.news_done),
            news_danger: own(&self.news_danger, &shared.news_danger),
            news_quiet: own(&self.news_quiet, &shared.news_quiet),
            farewell: own(&self.farewell, &shared.farewell),
            stand_aside: own(&self.stand_aside, &shared.stand_aside),
            walked_off: own(&self.walked_off, &shared.walked_off),
            yielded: own(&self.yielded, &shared.yielded),
            no_quarter: own(&self.no_quarter, &shared.no_quarter),
            stripped: own(&self.stripped, &shared.stripped),
            ..shared.clone()
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    classes: HashMap<Background, [Stranger; 3]>,
    basic: [Basic; 4],
    fighter: FieldWords,
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/temperaments.ron"));
        let b: Book = ron::from_str(&source).expect("data/text/temperaments.ron");
        assert!(Background::ALL.iter().all(|bg| b.classes.contains_key(bg)));
        b
    })
}

/// Every temperament's crew and cult lines, laid over the shared ones.
fn voices() -> &'static [(Parley, Parley); 4] {
    static VOICES: OnceLock<[(Parley, Parley); 4]> = OnceLock::new();
    VOICES.get_or_init(|| {
        let t = crate::text::text();
        std::array::from_fn(|i| {
            let b = &book().basic[i];
            (b.crew.over(&t.parley), b.cult.over(&t.cult))
        })
    })
}

impl World {
    fn temper(&self, name: &str, of: usize) -> usize {
        // FNV-1a, which must never change: it decides who people are.
        let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        let seed = self.region().map_or(0, |r| r.seed);
        crate::rng::Rng::new(seed ^ hash).below_incl(of as u32 - 1) as usize
    }

    pub(crate) fn stranger(&self, name: &str, class: Background) -> &'static Stranger {
        &book().classes[&class][self.temper(name, 3)]
    }

    pub(crate) fn basic_temper(&self, name: &str) -> &'static Basic {
        &book().basic[self.temper(name, 4)]
    }

    /// The hand on the bench is somebody else on every visit.
    pub(crate) fn bench_temper(&self) -> &'static Basic {
        self.basic_temper(&format!("bench {}", self.camp.visit))
    }

    /// The lines a band speaks in, by whoever leads it.
    pub(crate) fn voice(&self, g: usize) -> &'static Parley {
        let gang = &self.gangs[g];
        let (crew, cult) = &voices()[self.temper(&gang.leader_name, 4)];
        match gang.band {
            Band::Cult => cult,
            _ => crew,
        }
    }

    pub(crate) fn deal_words(&self, who: Partner, name: &str) -> &'static DealWords {
        match who {
            Partner::Walker(_, route) => {
                &self
                    .stranger(name, crate::camp_walkers::class_of(route))
                    .deal
            }
            Partner::Crew(_) => &self.basic_temper(name).deal,
        }
    }

    /// A burglar met on the road keeps their manner when they sign on.
    pub(crate) fn field_words(&self, h: usize) -> &'static FieldWords {
        if self.guests.fighter == Some(h) {
            return &book().fighter;
        }
        let hand = &self.hire.hands[h];
        let class = self
            .dealings
            .recruits()
            .filter(|_| hand.stray)
            .find(|&route| self.walker_name(route) == hand.name)
            .map(crate::camp_walkers::class_of);
        match class {
            Some(class) => &self.stranger(&hand.name, class).field,
            None => &self.basic_temper(&hand.name).field,
        }
    }
}

impl World {
    /// Everyone's own words, by their place in the list. Take them before
    /// coming home, while it is known who was met on the road.
    pub(crate) fn company_voices(&self) -> Vec<&'static FieldWords> {
        (0..self.hire.hands.len())
            .map(|h| self.field_words(h))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn field(f: &FieldWords) -> impl Iterator<Item = &String> {
        [&f.hired, &f.afraid, &f.hurt, &f.flees, &f.content]
            .into_iter()
            .inspect(|l| assert!(!l.is_empty()))
            .flatten()
    }

    fn deal(d: &DealWords) -> [&String; 5] {
        [&d.trade, &d.gossip, &d.hire, &d.agreed, &d.refused]
    }

    fn check(line: &str, slots: &[&str], seen: &mut BTreeSet<String>) {
        let mut rest = line.to_string();
        for slot in slots {
            rest = rest.replace(&format!("{{{slot}}}"), "");
        }
        assert!(
            !line.trim().is_empty() && !rest.contains(['{', '}', '[', ']']),
            "{line}"
        );
        assert!(line.chars().count() <= 210, "too long to say: {line}");
        assert!(seen.insert(line.into()), "said by two people: {line}");
    }

    #[test]
    fn every_temperament_has_its_own_words_for_everything() {
        let b = book();
        let mut seen = BTreeSet::new();
        for (class, three) in &b.classes {
            let names: BTreeSet<_> = three.iter().map(|s| &s.name).collect();
            assert_eq!(names.len(), 3, "{class:?}");
            for s in three {
                for line in [&s.greet, &s.ask, &s.answer, &s.ahead] {
                    check(line, &[], &mut seen);
                }
                check(&s.named, &["name", "looter"], &mut seen);
                assert!(s.named.contains("{name}"), "{}", s.named);
                for line in deal(&s.deal).into_iter().chain(field(&s.field)) {
                    check(line, &[], &mut seen);
                }
            }
        }
        for t in &b.basic {
            check(&t.named, &["looter"], &mut seen);
            check(&t.rival, &["haul"], &mut seen);
            check(&t.retired, &["day"], &mut seen);
            assert!(t.rival.contains("{haul}") && t.retired.contains("{day}"));
            for line in [&t.hail, &t.bench]
                .into_iter()
                .chain(deal(&t.deal))
                .chain(field(&t.field))
            {
                check(line, &[], &mut seen);
            }
            let s = &t.scavenger;
            for line in s.yields.iter().chain(&s.let_go) {
                check(line, &["name"], &mut seen);
            }
            for line in &s.yields_with {
                check(line, &["name", "item"], &mut seen);
            }
        }
        field(&b.fighter).for_each(|line| check(line, &[], &mut seen));
    }

    #[test]
    fn a_leader_names_the_price_and_the_way_in_any_temper() {
        for (crew, cult) in voices() {
            for p in [crew, cult] {
                for line in p.open.greedy.iter().chain(&p.haggled).chain(&p.soured) {
                    assert!(line.contains("{demand}"), "{line}");
                }
                for line in p.news_goal.iter().chain(&p.news_danger) {
                    assert!(line.contains("{dir}"), "{line}");
                }
                assert!(p.news_danger.iter().all(|l| l.contains("{what}")));
                let desperate = &p.open.desperate;
                assert!(desperate.iter().all(|l| l.contains("{hurt}")));
            }
            assert!(!crew.stripped.is_empty() && !crew.yielded.is_empty());
            assert!(cult.stripped.is_empty() && cult.yielded.is_empty());
        }
    }

    #[test]
    fn people_keep_their_temper_and_every_temper_is_met() {
        let bg = Background::Thief;
        let w = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        let later = {
            let mut w = w.clone();
            w.start_at_camp(30);
            w.camp.visit += 3;
            w
        };
        let mut met = BTreeSet::new();
        for name in &crate::text::text().living_given {
            for class in Background::ALL {
                let s = w.stranger(name, class);
                met.insert((class as usize, &s.name));
                assert!(std::ptr::eq(s, later.stranger(name, class)));
            }
            met.insert((99, &w.basic_temper(name).name));
            assert!(std::ptr::eq(w.basic_temper(name), later.basic_temper(name)));
        }
        assert_eq!(met.len(), 27 + 4);
    }

    #[test]
    fn a_burglar_keeps_their_manner_underground_and_varashi_hers() {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        w.start_at_camp(30);
        w.no_wandering = true;
        w.earn(5000, &mut Vec::new());
        let walker = w.camp_walkers()[0];
        w.player_mut().pos = walker.pos.offset(0, 1);
        w.refresh_sight();
        let who = Partner::Walker(w.camp.visit, walker.route);
        let name = w.walker_name(walker.route);
        let page = w
            .burglar_page(who, crate::burglars::Page::Hire, "")
            .unwrap();
        let own = w.stranger(&name, walker.background);
        assert!(page.line.starts_with(&own.deal.hire), "{}", page.line);
        let join = page
            .replies
            .iter()
            .find_map(|r| match &r.next {
                crate::dialogue::Next::Act(a) => Some(a.clone()),
                _ => None,
            })
            .unwrap();
        w.perform(join);
        let h = w.hire.hands.iter().position(|h| h.name == name).unwrap();
        assert!(std::ptr::eq(w.field_words(h), &own.field));
        w.guests.fighter = Some(h);
        assert!(std::ptr::eq(w.field_words(h), &book().fighter));
    }
}
