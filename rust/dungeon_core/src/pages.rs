//! The creature journal (part 13c): knowledge as progression. A page for
//! each kind of creature, begun at first sight. Four routes fill it in: a
//! creature heard out of sight gives its signs, a Lore check passed on
//! Examine gives what is known of it, a rumour bought that names it gives
//! whichever of those two is missing, and one put down in front of the
//! looter shows how it falls. A whole page (signs, what is known, how it
//! falls) shows the creature's numbers.
//!
//! Pages belong to the world, not the looter: they survive a death and go
//! with the region's traveller from field to field.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::{ActorId, ActorKind};
use crate::check::{self, Difficulty, Modifier};
use crate::rules::Skill;
use crate::world::{Event, World};

/// One page of the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    pub kind: ActorKind,
    /// The looter has set eyes on one.
    pub seen: bool,
    /// Its signs: heard out of sight, or told.
    pub tell: bool,
    /// What is known of it: a Lore check passed, or told.
    pub lore: bool,
    /// How it falls: one put down in front of the looter.
    pub counter: bool,
    /// How many were put down in front of the looter.
    pub fallen: u16,
    /// The visit to camp of the last failed Lore check on it, plus one;
    /// 0 for none. One try a visit.
    pub tried: u32,
}

impl Page {
    fn new(kind: ActorKind) -> Self {
        Self {
            kind,
            seen: false,
            tell: false,
            lore: false,
            counter: false,
            fallen: 0,
            tried: 0,
        }
    }

    /// Signs, what is known, and how it falls are all written.
    pub fn whole(&self) -> bool {
        self.tell && self.lore && self.counter
    }

    /// How many of its four lines are filled (seen counts as one).
    pub fn filled(&self) -> usize {
        [self.seen, self.tell, self.lore, self.counter]
            .iter()
            .filter(|b| **b)
            .count()
    }
}

/// The words of `data/text/pages.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PagesText {
    pub seen: String,
    pub tell: String,
    pub lore: String,
    pub counter: String,
    pub tell_heard: String,
    pub tell_told: String,
    pub lore_read: String,
    pub lore_told: String,
    pub lore_failed: String,
    pub counter_seen: String,
    pub whole: String,
    pub fallen: String,
    pub missing: String,
}

/// What `data/text/creatures.ron` says of one creature; only the parts
/// the journal reads.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CreatureWords {
    pub id: String,
    pub tell: String,
    pub lore: String,
    pub death: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct CreatureFile {
    creatures: Vec<CreatureWords>,
}

pub fn parse(words: &str, creatures: &str) -> Result<(PagesText, Vec<CreatureWords>), String> {
    let at = |file: &str, e: ron::error::SpannedError| {
        format!(
            "{file}, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    };
    let t: PagesText = ron::from_str(words).map_err(|e| at("data/text/pages.ron", e))?;
    let c: CreatureFile = ron::from_str(creatures).map_err(|e| at("data/text/creatures.ron", e))?;
    for kind in ActorKind::CREATURES {
        let id = text_id(kind);
        let Some(w) = c.creatures.iter().find(|w| w.id == id) else {
            return Err(format!("data/text/creatures.ron: nothing for {id}"));
        };
        if w.tell.is_empty() || w.lore.is_empty() {
            return Err(format!(
                "data/text/creatures.ron: {id} needs a tell and lore for the journal"
            ));
        }
    }
    Ok((t, c.creatures))
}

/// The id a creature's words go under in `data/text/creatures.ron`.
fn text_id(kind: ActorKind) -> String {
    match kind {
        ActorKind::RivalLooter | ActorKind::GangLeader => "looter_gang".into(),
        _ => crate::codex::creature_id(kind),
    }
}

static PAGES: OnceLock<(PagesText, Vec<CreatureWords>)> = OnceLock::new();

fn pages_data() -> &'static (PagesText, Vec<CreatureWords>) {
    PAGES.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let from_disk = cfg!(debug_assertions) && root.join("text/pages.ron").exists();
        let read = |name: &str, built_in: &str| {
            if from_disk {
                std::fs::read_to_string(root.join(name)).unwrap_or_else(|_| built_in.to_string())
            } else {
                built_in.to_string()
            }
        };
        let words = read(
            "text/pages.ron",
            include_str!("../../../data/text/pages.ron"),
        );
        let creatures = read(
            "text/creatures.ron",
            include_str!("../../../data/text/creatures.ron"),
        );
        let (t, mut c) = parse(&words, &creatures)
            .unwrap_or_else(|e| panic!("The game's data does not load. {e}"));
        for w in &mut c {
            w.tell = crate::text::fill(&w.tell);
            w.lore = crate::text::fill(&w.lore);
            w.death = crate::text::fill(&w.death);
        }
        (t, c)
    })
}

pub fn words() -> &'static PagesText {
    &pages_data().0
}

/// What the creature file says of a kind.
pub fn creature_words(kind: ActorKind) -> Option<&'static CreatureWords> {
    let id = text_id(kind);
    pages_data().1.iter().find(|w| w.id == id)
}

/// The kinds that have pages: those with a row in `data/creatures.ron`.
fn paged(kind: ActorKind) -> bool {
    ActorKind::CREATURES.contains(&kind)
}

/// The Lore check that names a creature: harder the deeper it lives.
fn lore_difficulty(tier: u32) -> Difficulty {
    match tier {
        0..=2 => Difficulty::Standard,
        3 | 4 => Difficulty::Hard,
        _ => Difficulty::Severe,
    }
}

fn named(line: &str, kind: ActorKind) -> String {
    line.replace("{name}", kind.name())
}

impl World {
    /// The journal's page on a kind, if it has one.
    pub fn page(&self, kind: ActorKind) -> Option<&Page> {
        self.pages.iter().find(|p| p.kind == kind)
    }

    fn page_mut(&mut self, kind: ActorKind) -> &mut Page {
        if let Some(i) = self.pages.iter().position(|p| p.kind == kind) {
            return &mut self.pages[i];
        }
        self.pages.push(Page::new(kind));
        self.pages.last_mut().expect("just pushed")
    }

    /// Fills one line of a page, with what is said of it, and says when
    /// the page is whole. False when the line was filled already.
    fn fill_page(
        &mut self,
        kind: ActorKind,
        line: fn(&mut Page) -> &mut bool,
        said: &str,
        events: &mut Vec<Event>,
    ) -> bool {
        let page = self.page_mut(kind);
        let slot = line(page);
        if *slot {
            return false;
        }
        *slot = true;
        let whole = page.whole();
        events.push(Event::Message(named(said, kind)));
        if whole {
            events.push(Event::Message(named(&words().whole, kind)));
        }
        true
    }

    /// Every turn: a page is begun, quietly, for each kind first seen.
    pub(crate) fn page_sights(&mut self) {
        if self.over.is_some() || self.at_camp() {
            return;
        }
        let level = self.player().pos.level;
        let new: Vec<ActorKind> = self
            .actors()
            .filter(|(id, a)| *id != ActorId::PLAYER && a.alive && a.revealed)
            .filter(|(_, a)| a.pos.level == level && paged(a.kind))
            .filter(|(_, a)| self.is_visible(a.pos))
            .map(|(_, a)| a.kind)
            .filter(|k| !self.page(*k).is_some_and(|p| p.seen))
            .collect();
        for kind in new {
            if self.page(kind).is_some_and(|p| p.seen) {
                continue;
            }
            self.page_mut(kind).seen = true;
        }
    }

    /// A creature heard out of sight: its signs.
    pub(crate) fn page_heard(&mut self, by: ActorId, events: &mut Vec<Event>) {
        let kind = self.actor(by).kind;
        if by == ActorId::PLAYER || !paged(kind) {
            return;
        }
        self.fill_page(kind, |p| &mut p.tell, &words().tell_heard, events);
    }

    /// A creature looked over: a Lore check for what is known of it, one
    /// try a visit to camp.
    pub(crate) fn page_examined(&mut self, target: ActorId, events: &mut Vec<Event>) {
        let kind = self.actor(target).kind;
        if !paged(kind) || self.page(kind).is_some_and(|p| p.lore) {
            return;
        }
        let visit = self.camp.visit + 1;
        if self.page(kind).is_some_and(|p| p.tried == visit) {
            return;
        }
        let tier = kind.stats().map_or(1, |s| s.tier);
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        let tongue = self.old_tongue();
        if tongue != 0 {
            modifiers.push(Modifier::new("the old tongue", tongue));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Lore,
            lore_difficulty(tier),
            modifiers,
        );
        let success = result.success;
        events.push(Event::Check(result));
        if success {
            self.fill_page(kind, |p| &mut p.lore, &words().lore_read, events);
            if let Some(w) = creature_words(kind) {
                events.push(Event::Message(w.lore.clone()));
            }
        } else {
            self.page_mut(kind).tried = visit;
            events.push(Event::Message(named(&words().lore_failed, kind)));
        }
    }

    /// A rumour bought that names a creature: its signs, or else what is
    /// known of it.
    pub(crate) fn page_told(&mut self, kind: ActorKind, events: &mut Vec<Event>) {
        if !paged(kind) {
            return;
        }
        if !self.fill_page(kind, |p| &mut p.tell, &words().tell_told, events) {
            self.fill_page(kind, |p| &mut p.lore, &words().lore_told, events);
        }
    }

    /// One put down in front of the looter: how it falls.
    pub(crate) fn page_fallen(&mut self, kind: ActorKind, events: &mut Vec<Event>) {
        if !paged(kind) {
            return;
        }
        let page = self.page_mut(kind);
        page.fallen = page.fallen.saturating_add(1);
        self.fill_page(kind, |p| &mut p.counter, &words().counter_seen, events);
    }

    /// The pages, in the order they were begun: each title, and its body.
    pub fn creature_pages(&self) -> Vec<(String, String)> {
        let w = words();
        self.pages
            .iter()
            .map(|p| {
                let name = p.kind.name();
                let mut title = name[..1].to_uppercase() + &name[1..];
                title.push_str(&format!(" ({} of 4)", p.filled()));
                let cw = creature_words(p.kind);
                let line = |filled: bool, text: Option<&str>| -> String {
                    match (filled, text) {
                        (true, Some(t)) => t.to_string(),
                        _ => w.missing.clone(),
                    }
                };
                let seen = if p.seen {
                    p.kind.description().to_string()
                } else {
                    w.missing.clone()
                };
                let mut body = vec![
                    format!("{}: {seen}", w.seen),
                    format!("{}: {}", w.tell, line(p.tell, cw.map(|c| c.tell.as_str()))),
                    format!("{}: {}", w.lore, line(p.lore, cw.map(|c| c.lore.as_str()))),
                ];
                let counter = if p.counter {
                    let death = cw.map_or(String::new(), |c| format!("{} ", c.death));
                    format!(
                        "{death}{}",
                        w.fallen.replace("{n}", &p.fallen.to_string())
                    )
                } else {
                    w.missing.clone()
                };
                body.push(format!("{}: {counter}", w.counter));
                // A whole page leads with the numbers.
                if p.whole() {
                    if let Some(s) = p.kind.stats() {
                        body.insert(0, format!(
                            "Tier {}. Attack {:+}, Defence {}, Damage {}, Armour {}, Threshold {}, Hits {}.",
                            s.tier, s.attack, s.defence, s.damage, s.armour, s.threshold, s.hits
                        ));
                    }
                }
                (title, body.join(" "))
            })
            .collect()
    }

    /// The pages in a line, for the test scripts: each kind and its count.
    pub fn pages_line(&self) -> String {
        let parts: Vec<String> = self
            .pages
            .iter()
            .map(|p| {
                format!(
                    "{} {}{}",
                    crate::codex::creature_id(p.kind),
                    p.filled(),
                    if p.whole() { " whole" } else { "" }
                )
            })
            .collect();
        format!("pages {}: {}", self.pages.len(), parts.join(", "))
    }

    /// For the test scripts: fills a page of a kind (its id, as in
    /// `data/creatures.ron`) by a route: "seen", "heard", "told",
    /// "fallen". Answers what was said, or `None` for no such kind.
    pub fn qa_page(&mut self, id: &str, route: &str) -> Option<Vec<Event>> {
        let kind = ActorKind::from_id(id).filter(|k| paged(*k))?;
        let mut events = Vec::new();
        match route {
            "seen" => self.page_mut(kind).seen = true,
            "heard" => {
                self.fill_page(kind, |p| &mut p.tell, &words().tell_heard, &mut events);
            }
            "told" => self.page_told(kind, &mut events),
            "fallen" => self.page_fallen(kind, &mut events),
            _ => return None,
        }
        Some(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::geom::GridPos;
    use crate::world::{Interaction, InteractionTarget};

    fn data_files() -> (String, String) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        (
            std::fs::read_to_string(root.join("text/pages.ron")).unwrap(),
            std::fs::read_to_string(root.join("text/creatures.ron")).unwrap(),
        )
    }

    /// A looter alone in the open with nothing else alive.
    fn alone() -> World {
        let bg = Background::Warrior;
        let mut w = World::new_practice(7, "Tess", bg.character(), Some(bg));
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        w.no_wandering = true;
        w.player_mut().pos = GridPos::new(0, 36, 16);
        w.refresh_sight();
        w
    }

    fn said(events: &[Event], line: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(line)))
    }

    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    #[test]
    fn every_creature_has_words_for_its_page() {
        let (p, c) = data_files();
        let (_, creatures) = parse(&p, &c).unwrap();
        for kind in ActorKind::CREATURES {
            assert!(creatures.iter().any(|w| w.id == text_id(kind)), "{kind:?}");
            assert!(creature_words(kind).is_some_and(|w| !w.tell.contains('[')));
        }
        assert!(parse(&p, &c.replace("id: \"wight\"", "id: \"wite\"")).is_err());
    }

    #[test]
    fn a_page_is_begun_at_first_sight_and_only_once() {
        let mut w = alone();
        let here = w.player().pos;
        let rat = w
            .spawn_actor(ActorKind::RatPack, here.offset(3, 0))
            .unwrap();
        w.actors[rat.0 as usize].revealed = true;
        w.refresh_sight();
        w.page_sights();
        assert!(w
            .page(ActorKind::RatPack)
            .is_some_and(|p| p.seen && p.filled() == 1));
        w.page_sights();
        assert_eq!(w.pages.len(), 1);
    }

    #[test]
    fn a_page_fills_by_each_of_its_four_routes_and_then_shows_its_numbers() {
        let mut w = alone();
        let kind = ActorKind::BoneWalker;
        // Heard out of sight: its signs.
        let here = w.player().pos;
        let walker = w.spawn_actor(kind, here.offset(30, 0)).unwrap();
        let mut events = Vec::new();
        w.page_heard(walker, &mut events);
        assert!(w.page(kind).is_some_and(|p| p.tell && !p.seen));
        assert!(said(&events, "You know the sound of the bone-walker"));
        // A rumour that names it: its signs are known, so what is known.
        let mut events = Vec::new();
        w.page_told(kind, &mut events);
        assert!(w.page(kind).is_some_and(|p| p.lore));
        assert!(said(&events, "What you were told of the bone-walker goes"));
        // Seen, and one put down in front of the looter.
        assert!(w.qa_page("bone_walker", "seen").is_some());
        let mut events = Vec::new();
        w.page_fallen(kind, &mut events);
        let page = w.page(kind).unwrap();
        assert!(page.whole() && page.filled() == 4 && page.fallen == 1);
        assert!(said(&events, "is whole"));
        let (title, body) = w.creature_pages().pop().unwrap();
        assert!(title.starts_with("Bone-walker (4 of 4)"), "{title}");
        let stats = kind.stats().unwrap();
        assert!(
            body.contains(&format!("Attack {:+}", stats.attack)),
            "{body}"
        );
        assert!(body.contains(&creature_words(kind).unwrap().tell));
        assert!(body.contains("Put down in front of you: 1."));
        // A page not yet whole keeps its numbers back.
        w.page_told(ActorKind::Ghoul, &mut Vec::new());
        let (title, body) = w.creature_pages().pop().unwrap();
        assert!(title.starts_with("Ghoul (1 of 4)"), "{title}");
        assert!(!body.contains("Attack") && body.contains(&words().missing));
    }

    #[test]
    fn a_lore_check_on_examine_fills_what_is_known_one_try_a_visit() {
        let mut w = alone();
        let here = w.player().pos;
        let ghoul = w.spawn_actor(ActorKind::Ghoul, here.offset(3, 0)).unwrap();
        w.actors[ghoul.0 as usize].revealed = true;
        w.refresh_sight();
        let examine = |w: &mut World| {
            w.perform(Action::Interact(
                InteractionTarget::Actor(ghoul),
                Interaction::Examine,
            ))
        };
        dice(&mut w, (1, 1));
        let events = examine(&mut w);
        assert!(said(&events, "it will not come"));
        assert!(!w.page(ActorKind::Ghoul).unwrap().lore);
        // No second try this visit, however the dice fall.
        dice(&mut w, (6, 6));
        let events = examine(&mut w);
        assert!(!events.iter().any(|e| matches!(e, Event::Check(_))));
        // Next visit, a good roll.
        w.camp.visit += 1;
        dice(&mut w, (6, 6));
        let events = examine(&mut w);
        assert!(w.page(ActorKind::Ghoul).unwrap().lore);
        assert!(said(
            &events,
            &creature_words(ActorKind::Ghoul).unwrap().lore
        ));
    }

    #[test]
    fn one_struck_down_in_sight_shows_how_it_falls() {
        let mut w = alone();
        let here = w.player().pos;
        let rat = w
            .spawn_actor(ActorKind::RatPack, here.offset(1, 0))
            .unwrap();
        w.refresh_sight();
        let hits = ActorKind::RatPack.stats().unwrap().hits;
        let mut events = Vec::new();
        w.hurt_creature(rat, hits, &mut events);
        assert!(w
            .page(ActorKind::RatPack)
            .is_some_and(|p| p.counter && p.fallen == 1));
    }

    #[test]
    fn the_journal_outlives_the_looter() {
        let mut w = alone();
        w.page_told(ActorKind::Wight, &mut Vec::new());
        w.page_fallen(ActorKind::Wight, &mut Vec::new());
        w.die("Killed by a test".into(), &mut Vec::new());
        w.next_looter(
            "Bera",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        let page = w.page(ActorKind::Wight).expect("the page stays");
        assert!(page.tell && page.counter);
    }
}
