//! The encyclopedia: an article for every creature of the bestiary,
//! every attribute, skill and item, and the pages that gather them.
//!
//! The prose is written by hand in `data/text/codex.ron`. The numbers
//! are not: every stat box and table here is built from the same rows
//! the rules read, so an article cannot fall behind a balance pass.
//!
//! Text in an article links to another with `[[id]]`, or `[[id|words]]`
//! to show other words, and names the setting with `[term]` keys as the
//! rest of the game's text does. [`spans`] splits a line into plain runs
//! and links for the screen.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::actor::ActorKind;
use crate::background::Background;
use crate::brew::recipes;
use crate::camp::{silver, Fare, Trader};
use crate::combat::{CreatureStats, Edge, Family};
use crate::data::data;
use crate::entity::{Condition, ItemCategory, ItemKind, Material};
use crate::rules::{self, Attribute, Skill};
use crate::text::fill;

/// What an article is about, which decides the stat box it carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Kind {
    /// A page that gathers others, or explains a rule.
    Page,
    Creature,
    Attribute,
    Skill,
    Item,
}

/// One piece of an article, in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// The words the game itself uses for the thing, set apart.
    Quote(String),
    /// The stat box: a label and a value a row.
    Facts(Vec<(String, String)>),
    Heading(String),
    Para(String),
    List(Vec<String>),
    Table {
        head: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub id: String,
    pub title: String,
    pub kind: Kind,
    /// Where it sits in the index: "Tier 2", "Weapons", "Wits".
    pub group: String,
    pub blocks: Vec<Block>,
}

impl Article {
    /// Every word of the article, for the search.
    pub fn plain(&self) -> String {
        let mut out = self.title.clone();
        let mut add = |s: &str| {
            out.push('\n');
            for span in spans(s) {
                match span {
                    Span::Text(t) => out.push_str(&t),
                    Span::Link { text, .. } => out.push_str(&text),
                }
            }
        };
        for block in &self.blocks {
            match block {
                Block::Quote(s) | Block::Heading(s) | Block::Para(s) => add(s),
                Block::List(items) => items.iter().for_each(|s| add(s)),
                Block::Facts(rows) => rows.iter().for_each(|(k, v)| add(&format!("{k} {v}"))),
                Block::Table { head, rows } => {
                    add(&head.join(" "));
                    rows.iter().for_each(|r| add(&r.join(" ")));
                }
            }
        }
        out
    }
}

/// A run of text, or a link to another article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Span {
    Text(String),
    Link { id: String, text: String },
}

/// Splits a line at its `[[links]]`. A link with no words of its own
/// shows the title of what it points to, in lower case where the thing
/// is a common noun.
pub fn spans(s: &str) -> Vec<Span> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(start) = rest.find("[[") {
        let Some(len) = rest[start..].find("]]") else {
            break;
        };
        if start > 0 {
            out.push(Span::Text(rest[..start].to_string()));
        }
        let inner = &rest[start + 2..start + len];
        let (id, text) = match inner.split_once('|') {
            Some((id, text)) => (id.trim().to_string(), text.to_string()),
            None => {
                let id = inner.trim().to_string();
                let text = link_text(&id);
                (id, text)
            }
        };
        out.push(Span::Link { id, text });
        rest = &rest[start + len + 2..];
    }
    if !rest.is_empty() {
        out.push(Span::Text(rest.to_string()));
    }
    out
}

fn link_text(id: &str) -> String {
    match codex().get(id) {
        Some(a) if matches!(a.kind, Kind::Skill | Kind::Attribute) => a.title.clone(),
        Some(a) => lower_first(&a.title),
        None => id.replace('_', " "),
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

// ---------------------------------------------------------------------
// The file.

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    /// The index: each heading with the groups under it, in order.
    contents: Vec<(String, Vec<String>)>,
    articles: Vec<Written>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    id: String,
    #[serde(default)]
    title: Option<String>,
    kind: Kind,
    #[serde(default)]
    group: Option<String>,
    /// The game's own words for it, where the generated ones are not
    /// the best: otherwise the examine text is used.
    #[serde(default)]
    quote: Option<String>,
    lead: Vec<String>,
    #[serde(default)]
    sections: Vec<Section>,
    #[serde(default)]
    notes: Vec<String>,
    #[serde(default)]
    see_also: Vec<String>,
    /// A line for the tables that list it, where one does.
    #[serde(default)]
    brief: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Section {
    heading: String,
    #[serde(default)]
    text: Vec<String>,
    #[serde(default)]
    list: Vec<String>,
    /// A table built from the data, by name.
    #[serde(default)]
    table: Option<String>,
    /// Text after the list or table.
    #[serde(default)]
    after: Vec<String>,
}

/// A row of the item and creature text files, of which only the
/// examine line is read here.
#[derive(Debug, Clone, Deserialize)]
struct Examine {
    id: String,
    #[serde(default)]
    examine: String,
}

fn examines(text: &str) -> BTreeMap<String, String> {
    // The text files hold more than this needs; only the examine lines
    // are read, so the rest is left to its own loader.
    let options = ron::Options::default();
    let mut out = BTreeMap::new();
    if let Ok(v) = options.from_str::<ron::Value>(text) {
        if let Ok(map) = v.into_rust::<BTreeMap<String, ron::Value>>() {
            for (_, list) in map {
                if let Ok(rows) = list.into_rust::<Vec<ron::Value>>() {
                    for row in rows {
                        if let Ok(e) = row.into_rust::<Examine>() {
                            if !e.examine.is_empty() {
                                out.insert(e.id, e.examine);
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------
// The encyclopedia.

pub struct Codex {
    articles: Vec<Article>,
    by_id: BTreeMap<String, usize>,
    contents: Vec<(String, Vec<String>)>,
}

static CODEX: OnceLock<Codex> = OnceLock::new();

/// What the looter sees on looking closely at a kind of thing.
pub(crate) fn examine_item(kind: ItemKind) -> Option<&'static str> {
    static LINES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    LINES
        .get_or_init(|| examines(include_str!("../../../data/text/items.ron")))
        .get(&item_id(kind))
        .map(String::as_str)
}

/// The encyclopedia, built on first use.
pub fn codex() -> &'static Codex {
    CODEX.get_or_init(
        || match build(include_str!("../../../data/text/codex.ron")) {
            Ok(c) => c,
            Err(e) => panic!("The encyclopedia does not load. {e}"),
        },
    )
}

impl Codex {
    pub fn articles(&self) -> &[Article] {
        &self.articles
    }

    pub fn get(&self, id: &str) -> Option<&Article> {
        self.by_id.get(id).map(|i| &self.articles[*i])
    }

    /// The front page.
    pub fn home(&self) -> &Article {
        self.get("encyclopedia").expect("checked when built")
    }

    /// The index as the screen lists it: headings, each with its
    /// articles in order. A heading names groups; an article belongs
    /// under the heading that names its group.
    pub fn index(&self) -> Vec<(String, Vec<&Article>)> {
        self.contents
            .iter()
            .map(|(heading, groups)| {
                let mut list: Vec<&Article> = Vec::new();
                for g in groups {
                    list.extend(self.articles.iter().filter(|a| &a.group == g));
                }
                (heading.clone(), list)
            })
            .collect()
    }

    /// Articles whose title holds every word of the query first, then
    /// those whose text does, each lot in index order.
    pub fn search(&self, query: &str) -> Vec<&Article> {
        let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let order: Vec<&Article> = self.index().into_iter().flat_map(|(_, a)| a).collect();
        let title: Vec<&Article> = order
            .iter()
            .copied()
            .filter(|a| {
                let t = a.title.to_lowercase();
                words.iter().all(|w| t.contains(w.as_str()))
            })
            .collect();
        let body: Vec<&Article> = order
            .iter()
            .copied()
            .filter(|a| !title.iter().any(|t| t.id == a.id))
            .filter(|a| {
                let t = a.plain().to_lowercase();
                words.iter().all(|w| t.contains(w.as_str()))
            })
            .collect();
        title.into_iter().chain(body).collect()
    }
}

fn build(source: &str) -> Result<Codex, String> {
    let ron =
        ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    let file: File = ron.from_str(source).map_err(|e| {
        format!(
            "data/text/codex.ron, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })?;
    let mut quotes = examines(include_str!("../../../data/text/items.ron"));
    quotes.extend(examines(include_str!("../../../data/text/creatures.ron")));
    // The titles and table lines first, for the pages that list others.
    let mut known = Known::default();
    for w in &file.articles {
        let title = title_of(w, &subject(w.kind, &w.id)?)?;
        if known.titles.insert(w.id.clone(), title).is_some() {
            return Err(format!("data/text/codex.ron: {} is written twice", w.id));
        }
        if let Some(b) = &w.brief {
            known.briefs.insert(w.id.clone(), fill(b));
        }
    }
    let mut articles = Vec::new();
    let mut by_id = BTreeMap::new();
    for w in file.articles {
        let article = make(w, &quotes, &known)?;
        by_id.insert(article.id.clone(), articles.len());
        articles.push(article);
    }
    let codex = Codex {
        articles,
        by_id,
        contents: file.contents,
    };
    if codex.get("encyclopedia").is_none() {
        return Err("data/text/codex.ron: there is no front page".into());
    }
    Ok(codex)
}

/// What a written article is about, found by its id.
enum Subject {
    None,
    Creature(ActorKind),
    Attribute(Attribute),
    Skill(Skill),
    Item(ItemKind),
}

/// The id an article about a kind has: its name in snake case.
pub fn snake(debug: &str) -> String {
    let mut out = String::new();
    for (i, c) in debug.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

pub fn creature_id(kind: ActorKind) -> String {
    snake(&format!("{kind:?}"))
}

pub fn item_id(kind: ItemKind) -> String {
    snake(&format!("{kind:?}"))
}

pub fn skill_id(skill: Skill) -> String {
    snake(&format!("{skill:?}"))
}

pub fn attribute_id(a: Attribute) -> String {
    snake(&format!("{a:?}"))
}

fn subject(kind: Kind, id: &str) -> Result<Subject, String> {
    let missing = || format!("data/text/codex.ron: {id} names no {kind:?}");
    Ok(match kind {
        Kind::Page => Subject::None,
        Kind::Creature => ActorKind::CREATURES
            .iter()
            .find(|k| creature_id(**k) == id)
            .map_or(Subject::None, |k| Subject::Creature(*k)),
        Kind::Attribute => Subject::Attribute(
            *Attribute::ALL
                .iter()
                .find(|a| attribute_id(**a) == id)
                .ok_or_else(missing)?,
        ),
        Kind::Skill => Subject::Skill(
            *Skill::ALL
                .iter()
                .find(|s| skill_id(**s) == id)
                .ok_or_else(missing)?,
        ),
        Kind::Item => Subject::Item(
            *ItemKind::ALL
                .iter()
                .find(|k| item_id(**k) == id)
                .ok_or_else(missing)?,
        ),
    })
}

/// What the first reading of the file learns: every title, and the
/// lines the tables use.
#[derive(Default)]
struct Known {
    titles: BTreeMap<String, String>,
    briefs: BTreeMap<String, String>,
}

fn title_of(w: &Written, subject: &Subject) -> Result<String, String> {
    Ok(match (&w.title, subject) {
        (Some(t), _) => t.clone(),
        (None, Subject::Creature(k)) => capital(k.name()),
        (None, Subject::Item(k)) => capital(k.name()),
        (None, Subject::Skill(s)) => s.name().to_string(),
        (None, Subject::Attribute(a)) => a.name().to_string(),
        (None, Subject::None) => {
            return Err(format!("data/text/codex.ron: {} needs a title", w.id))
        }
    })
}

fn make(w: Written, quotes: &BTreeMap<String, String>, known: &Known) -> Result<Article, String> {
    let subject = subject(w.kind, &w.id)?;
    let title = title_of(&w, &subject)?;
    let group = match (&w.group, &subject) {
        (Some(g), _) => g.clone(),
        (None, Subject::Creature(k)) => format!("Tier {}", k.stats().map_or(1, |s| s.tier)),
        (None, Subject::Item(k)) => item_group(*k).to_string(),
        (None, Subject::Skill(s)) => s.attribute().name().to_string(),
        (None, Subject::Attribute(_)) => "Attributes".to_string(),
        (None, Subject::None) => "Pages".to_string(),
    };
    let mut blocks = Vec::new();
    let quote = w.quote.clone().or_else(|| quotes.get(&w.id).cloned());
    if let Some(q) = quote {
        blocks.push(Block::Quote(fill(&q)));
    }
    let facts = match &subject {
        Subject::Creature(k) => creature_facts(*k),
        Subject::Item(k) => item_facts(*k),
        Subject::Skill(s) => skill_facts(*s),
        Subject::Attribute(a) => attribute_facts(*a),
        Subject::None => Vec::new(),
    };
    if !facts.is_empty() {
        blocks.push(Block::Facts(facts));
    }
    blocks.extend(w.lead.iter().map(|p| Block::Para(fill(p))));
    for s in &w.sections {
        blocks.push(Block::Heading(s.heading.clone()));
        blocks.extend(s.text.iter().map(|p| Block::Para(fill(p))));
        if !s.list.is_empty() {
            blocks.push(Block::List(s.list.iter().map(|p| fill(p)).collect()));
        }
        if let Some(name) = &s.table {
            blocks.push(
                table(name, known)
                    .ok_or_else(|| format!("data/text/codex.ron: no table called {name}"))?,
            );
        }
        blocks.extend(s.after.iter().map(|p| Block::Para(fill(p))));
    }
    if !w.notes.is_empty() {
        blocks.push(Block::Heading("Notes".into()));
        blocks.push(Block::List(w.notes.iter().map(|p| fill(p)).collect()));
    }
    if !w.see_also.is_empty() {
        blocks.push(Block::Heading("See also".into()));
        blocks.push(Block::List(
            w.see_also
                .iter()
                .map(|id| match known.titles.get(id) {
                    Some(t) => format!("[[{id}|{t}]]"),
                    None => format!("[[{id}]]"),
                })
                .collect(),
        ));
    }
    Ok(Article {
        id: w.id,
        title,
        kind: w.kind,
        group,
        blocks,
    })
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

// ---------------------------------------------------------------------
// Stat boxes.

fn family_name(f: Family) -> &'static str {
    match f {
        Family::Vermin => "Vermin",
        Family::Risen => "Risen dead",
        Family::Spirit => "Spirit",
        Family::Construct => "Construct",
        Family::Living => "Living",
    }
}

fn family_link(f: Family) -> String {
    format!("[[bestiary|{}]]", family_name(f))
}

/// Turns per step, as a looter reads it.
fn pace(p: u32) -> String {
    let whole = p / 100;
    let part = p % 100;
    if part == 0 {
        format!("{whole}")
    } else if part.is_multiple_of(10) {
        format!("{whole}.{}", part / 10)
    } else {
        format!("{whole}.{part:02}")
    }
}

/// The short names of what a creature does beyond its numbers.
pub fn traits(s: &CreatureStats) -> Vec<&'static str> {
    let t = &s.traits;
    let mut out = Vec::new();
    for (on, name) in [
        (s.bone, "bone"),
        (s.swarm, "swarm"),
        (s.grabs, "grabs"),
        (t.drains, "drains"),
        (t.drawn_to_light, "drawn to light"),
        (t.shell, "shell"),
        (t.chews, "chews rope"),
        (t.numbing, "numbing"),
        (t.flanks, "flanks"),
        (t.venom, "venom"),
        (t.lurks, "lurks"),
        (t.water_bound > 0, "water-bound"),
        (t.burns, "burns"),
        (t.stone, "stone"),
        (t.spirit, "spirit"),
        (t.ignores_armour, "ignores armour"),
        (t.stairs, "takes stairs"),
    ] {
        if on {
            out.push(name);
        }
    }
    out
}

fn creature_facts(kind: ActorKind) -> Vec<(String, String)> {
    let Some(s) = kind.stats() else {
        return Vec::new();
    };
    let mut rows = vec![
        ("Family".to_string(), family_link(s.family)),
        ("Tier".to_string(), s.tier.to_string()),
        ("Attack".to_string(), format!("+{}", s.attack)),
        ("Defence".to_string(), s.defence.to_string()),
        ("Damage".to_string(), s.damage.to_string()),
        ("Armour".to_string(), s.armour.to_string()),
        ("Wound threshold".to_string(), s.threshold.to_string()),
        ("Hits".to_string(), s.hits.to_string()),
        (
            "Pace".to_string(),
            if s.pace_x100 == 100 {
                "1 turn a step".to_string()
            } else {
                format!("{} turns a step", pace(s.pace_x100))
            },
        ),
        (
            "Morale".to_string(),
            s.morale
                .map_or("never breaks".to_string(), |m| m.to_string()),
        ),
        ("Initiative".to_string(), s.initiative.to_string()),
        (
            "Sight".to_string(),
            format!("{} in the dark, {} to a light", s.sight, s.sight_of_light),
        ),
    ];
    // Only the dead and spirits frighten by being seen.
    if matches!(s.family, Family::Risen | Family::Spirit) {
        rows.push((
            "Dread on sight".to_string(),
            s.dread.unwrap_or(s.tier).to_string(),
        ));
    }
    let (least, most) = s.group;
    if most > 1 {
        let n = if least == most {
            format!("{least}")
        } else {
            format!("{least} to {most}")
        };
        rows.push(("Found".to_string(), format!("{n} together")));
    } else {
        rows.push(("Found".to_string(), "alone".to_string()));
    }
    let t = traits(&s);
    if !t.is_empty() {
        rows.push(("Special".to_string(), t.join(", ")));
    }
    rows
}

fn item_group(kind: ItemKind) -> &'static str {
    use ItemKind as K;
    match kind.def().category {
        ItemCategory::Weapon => "Weapons",
        ItemCategory::Wearable => "Armour and clothing",
        ItemCategory::Container => "Containers",
        ItemCategory::Loot => "Grave goods",
        ItemCategory::Tool => match kind {
            K::Torch | K::OilLamp | K::OilFlask => "Light",
            K::Bandage | K::Rations | K::Waterskin | K::WoodenMug | K::BeerSkin | K::Arrows => {
                "Supplies"
            }
            K::HealingDraught
            | K::Antidote
            | K::FirePot
            | K::BrightOil
            | K::SmokePot
            | K::GhostSalt
            | K::FlaskOfSpirits
            | K::WeakVenom
            | K::StrongVenom
            | K::SleepDust => "Brews and pots",
            K::BogHerbs
            | K::SpiderGland
            | K::GraveMold
            | K::Plank
            | K::BurialCloth
            | K::Salt
            | K::Wax
            | K::SmallPot => "Ingredients",
            _ => "Tools",
        },
    }
}

fn made_by(kind: ItemKind) -> Option<&'static crate::brew::RecipeDef> {
    recipes().recipes.iter().find(|r| r.makes.0 == kind)
}

fn edge_name(e: Edge) -> &'static str {
    match e {
        Edge::Edged => "edged",
        Edge::Pointed => "pointed",
        Edge::Blunt => "blunt",
    }
}

fn stones(tenths: u32) -> String {
    if tenths.is_multiple_of(10) {
        format!("{}", tenths / 10)
    } else {
        format!("{}.{}", tenths / 10, tenths % 10)
    }
}

fn weight(tenths: u32) -> String {
    match tenths {
        0 => "next to nothing".to_string(),
        10 => "1 stone".to_string(),
        t => format!("{} stones", stones(t)),
    }
}

fn turns(x100: u32) -> String {
    match x100 {
        100 => "1 turn".to_string(),
        50 => "half a turn".to_string(),
        t => format!("{} turns", pace(t)),
    }
}

fn traders(kind: ItemKind) -> Vec<String> {
    // One line a trader: "Hild Ironmouth (the smith): iron; steel from
    // the palisade".
    let mut out: Vec<(Trader, Vec<String>)> = Vec::new();
    if matches!(kind, ItemKind::WoodenMug | ItemKind::BeerSkin) {
        out.push((Trader::Keeper, Vec::new()));
    }
    for row in &data().camp.stock {
        if row.item != kind {
            continue;
        }
        let metal = row.metal.map(|m| m.name()).unwrap_or("");
        let when = match row.stage {
            crate::camp::Stage::Camp => String::new(),
            s => format!("from the {}", s.name().to_lowercase()),
        };
        let what = [metal, when.as_str()]
            .iter()
            .filter(|w| !w.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        match out.iter_mut().find(|(t, _)| *t == row.trader) {
            Some((_, ways)) => {
                if !ways.contains(&what) {
                    ways.push(what)
                }
            }
            None => out.push((row.trader, vec![what])),
        }
    }
    out.into_iter()
        .map(|(t, ways)| {
            let who = format!("{} ({})", capital(t.name()), trader_trade(t));
            let ways: Vec<String> = ways.into_iter().filter(|w| !w.is_empty()).collect();
            if ways.is_empty() {
                who
            } else {
                format!("{who}: {}", ways.join(", "))
            }
        })
        .collect()
}

/// A name with a count before it: "4 bandages", "6 torches".
fn counted(name: &str, n: u32) -> String {
    if n == 1 || name.ends_with('s') {
        return name.to_string();
    }
    if name.ends_with("ch") || name.ends_with("sh") || name.ends_with('x') {
        return format!("{name}es");
    }
    format!("{name}s")
}

fn trader_trade(t: Trader) -> &'static str {
    match t {
        Trader::Fence => "the fence",
        Trader::Smith => "the smith",
        Trader::Outfitter => "the outfitter",
        Trader::Keeper => "the alehouse",
        Trader::Diggers => "the old diggers",
        Trader::Bonesetter => "the bonesetter",
        Trader::Witch => "the witch",
        Trader::Hiring => "the hiring post",
        Trader::Patron => "the patron",
        Trader::Keepers => "the Sealkeepers",
        Trader::Collector | Trader::Goldsmith => &t.person().place,
    }
}

fn difficulty_name(d: crate::check::Difficulty) -> String {
    format!("{d:?}")
}

// A mug comes with a drink and the looter brings their own skin.
// The keeper's prices differ from the value of the vessels at the fence.
fn item_price(kind: ItemKind) -> String {
    let order = match kind {
        ItemKind::WoodenMug => Fare::Mug,
        ItemKind::BeerSkin => Fare::Beer,
        _ => return kind.def().price.to_string(),
    };
    silver(data().camp.fare[order as usize].tenths)
}

fn item_facts(kind: ItemKind) -> Vec<(String, String)> {
    let d = kind.def();
    let mut rows = vec![
        ("Type".to_string(), String::new()),
        (
            "Size".to_string(),
            if d.size == (1, 1) {
                "1 cell".to_string()
            } else {
                format!("{} by {} cells", d.size.0, d.size.1)
            },
        ),
        ("Weight".to_string(), weight(d.weight)),
    ];
    if let Some(type_row) = rows.first_mut() {
        type_row.1 = match item_group(kind) {
            "Weapons" => "Weapon".into(),
            "Armour and clothing" => "Armour and clothing".into(),
            "Containers" => "Container".into(),
            "Grave goods" => "Grave good".into(),
            "Brews and pots" => "Brew".into(),
            "Ingredients" => "Ingredient".into(),
            "Light" => "Light".into(),
            "Supplies" => "Supply".into(),
            _ => "Tool".into(),
        };
    }
    match d.makes {
        Some((copper, bronze, silver, gold)) => rows.push((
            "Value".to_string(),
            format!("{copper} in copper or clay, {bronze} in bronze, {silver} in silver, {gold} in gold"),
        )),
        None if d.wears => rows.push((
            "Price".to_string(),
            format!("{} silver in iron, average condition", d.price),
        )),
        None if kind == ItemKind::Coins => {
            rows.push(("Value".to_string(), "by the coin: see [[coins]]".to_string()))
        }
        None if kind == ItemKind::Gem => {
            rows.push(("Value".to_string(), "by the stone: see [[gem]]".to_string()))
        }
        None => rows.push(("Price".to_string(), format!("{} silver", item_price(kind)))),
    }
    if d.bundle > 1 {
        rows.push(("Sold as".to_string(), format!("a bundle of {}", d.bundle)));
    }
    if d.stack > 1 {
        rows.push(("Stack".to_string(), format!("{} to a cell", d.stack)));
    }
    if !d.slots.is_empty() {
        let slots: Vec<&str> = d.slots.iter().map(|s| s.name()).collect();
        rows.push(("Worn or held".to_string(), slots.join(", ")));
    }
    if let Some(w) = d.weapon {
        rows.push((
            "Damage".to_string(),
            format!("{}, {}", w.damage, edge_name(w.edge)),
        ));
        rows.push(("Strike".to_string(), turns(w.turns_x100)));
        rows.push((
            "Hands".to_string(),
            if w.two_handed { "two" } else { "one" }.to_string(),
        ));
        if w.parry != 0 {
            rows.push(("Parry".to_string(), format!("+{}", w.parry)));
        }
        if w.to_hit != 0 {
            rows.push(("To hit".to_string(), format!("{}", w.to_hit)));
        }
        if w.reach {
            rows.push(("Reach".to_string(), "2 tiles".to_string()));
        }
        if w.ranged {
            rows.push((
                "Shoots".to_string(),
                "with [[marksmanship|Marksmanship]], needs [[arrows]]".to_string(),
            ));
        }
    }
    if let Some((at, armour)) = d.armour {
        rows.push((
            "Armour".to_string(),
            format!("{armour}, {}", format!("{at:?}").to_lowercase()),
        ));
    }
    if d.shield != 0 {
        rows.push(("Defence".to_string(), format!("+{}", d.shield)));
    }
    if let Some((w, h)) = d.storage {
        rows.push(("Holds".to_string(), format!("{w} by {h} cells")));
    }
    if d.wears {
        rows.push((
            "Metal".to_string(),
            "takes a metal and wears with use; see [[metals_and_condition]]".to_string(),
        ));
    }
    if d.fragile {
        rows.push((
            "Fragile".to_string(),
            "breaks if dropped or thrown".to_string(),
        ));
    }
    if let Some(r) = made_by(kind) {
        let needs: Vec<String> = r
            .needs
            .iter()
            .map(|(k, n)| format!("{n} [[{}|{}]]", item_id(*k), counted(k.name(), *n)))
            .chain(r.trinket.then(|| "a ring, brooch or arm ring".to_string()))
            .collect();
        rows.push((
            "Made by".to_string(),
            format!(
                "[[{}|{}]] ({}), from {}",
                skill_id(r.skill),
                r.skill.name(),
                difficulty_name(r.difficulty),
                needs.join(", ")
            ),
        ));
    }
    let sold = traders(kind);
    if !sold.is_empty() {
        rows.push(("Sold by".to_string(), sold.join("; ")));
    }
    if data().camp.witch_buys.contains(&kind) {
        rows.push((
            "Bought by".to_string(),
            "the witch, at full value".to_string(),
        ));
    }
    rows
}

fn step_costs(skill: bool) -> String {
    let steps: Vec<String> = (2..=rules::MAX_RATING)
        .map(|r| {
            let cost = if skill {
                rules::skill_total_cost(r) - rules::skill_total_cost(r - 1)
            } else {
                rules::attribute_total_cost(r) - rules::attribute_total_cost(r - 1)
            };
            format!("{r}: {cost}")
        })
        .collect();
    steps.join(", ")
}

fn backgrounds_with(rating: impl Fn(&crate::data::BackgroundDef) -> Option<u8>) -> String {
    let mut list: Vec<(u8, String)> = Background::ALL
        .iter()
        .filter_map(|b| {
            let def = data().background(*b);
            rating(def).map(|r| (r, format!("{} {r}", def.name)))
        })
        .collect();
    list.sort_by_key(|b| std::cmp::Reverse(b.0));
    if list.is_empty() {
        "none".to_string()
    } else {
        list.into_iter()
            .map(|(_, s)| s)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn skill_facts(skill: Skill) -> Vec<(String, String)> {
    let a = skill.attribute();
    let mut rows = vec![
        (
            "Attribute".to_string(),
            format!("[[{}|{}]]", attribute_id(a), a.name()),
        ),
        (
            "Rating".to_string(),
            format!(
                "{} to {}, starts at {}",
                rules::MIN_RATING,
                rules::MAX_RATING,
                rules::SKILL_START
            ),
        ),
        ("Points a step".to_string(), step_costs(true)),
    ];
    if !skill.supports().is_empty() {
        let s: Vec<String> = skill
            .supports()
            .iter()
            .map(|s| format!("[[{}|{}]]", skill_id(*s), s.name()))
            .collect();
        rows.push(("Supports".to_string(), s.join(", ")));
    }
    let helped: Vec<String> = Skill::ALL
        .iter()
        .filter(|s| s.supports().contains(&skill))
        .map(|s| format!("[[{}|{}]]", skill_id(*s), s.name()))
        .collect();
    if !helped.is_empty() {
        rows.push(("Supported by".to_string(), helped.join(", ")));
    }
    rows.push((
        "Backgrounds".to_string(),
        backgrounds_with(|d| d.skills.iter().find(|(s, _)| *s == skill).map(|(_, r)| *r)),
    ));
    rows
}

fn attribute_facts(a: Attribute) -> Vec<(String, String)> {
    let skills: Vec<String> = a
        .skills()
        .iter()
        .map(|s| format!("[[{}|{}]]", skill_id(*s), s.name()))
        .collect();
    vec![
        ("Governs".to_string(), skills.join(", ")),
        (
            "Rating".to_string(),
            format!(
                "{} to {}, starts at {}",
                rules::MIN_RATING,
                rules::MAX_RATING,
                rules::ATTRIBUTE_START
            ),
        ),
        ("Points a step".to_string(), step_costs(false)),
        (
            "Lowered to 1".to_string(),
            format!("gives back {} points", -rules::attribute_total_cost(1)),
        ),
        (
            "Backgrounds".to_string(),
            backgrounds_with(|d| d.attributes.iter().find(|(x, _)| *x == a).map(|(_, r)| *r)),
        ),
    ]
}

// ---------------------------------------------------------------------
// Tables for the gathering pages.

fn row(cells: &[String]) -> Vec<String> {
    cells.to_vec()
}

fn link(id: &str, words: &str) -> String {
    format!("[[{id}|{words}]]")
}

fn items_in(group: &str) -> Vec<ItemKind> {
    ItemKind::ALL
        .iter()
        .copied()
        .filter(|k| item_group(*k) == group)
        .collect()
}

fn table(name: &str, known: &Known) -> Option<Block> {
    let s = |x: &str| x.to_string();
    let (head, rows): (Vec<String>, Vec<Vec<String>>) = match name {
        "creatures" => {
            let mut rows: Vec<(u32, Vec<String>)> = ActorKind::CREATURES
                .iter()
                .filter_map(|k| {
                    let st = k.stats()?;
                    Some((
                        st.tier,
                        row(&[
                            link(&creature_id(*k), &capital(k.name())),
                            st.tier.to_string(),
                            s(family_name(st.family)),
                            format!("+{}", st.attack),
                            st.defence.to_string(),
                            st.damage.to_string(),
                            st.armour.to_string(),
                            st.hits.to_string(),
                        ]),
                    ))
                })
                .collect();
            // By tier, keeping the roster's order within one.
            rows.sort_by_key(|(tier, _)| *tier);
            (
                vec![
                    s("Creature"),
                    s("Tier"),
                    s("Family"),
                    s("Atk"),
                    s("Def"),
                    s("Dmg"),
                    s("Arm"),
                    s("Hits"),
                ],
                rows.into_iter().map(|(_, r)| r).collect(),
            )
        }
        "attributes" => (
            vec![s("Attribute"), s("Governs")],
            Attribute::ALL
                .iter()
                .map(|a| {
                    row(&[
                        link(&attribute_id(*a), a.name()),
                        a.skills()
                            .iter()
                            .map(|x| link(&skill_id(*x), x.name()))
                            .collect::<Vec<_>>()
                            .join(", "),
                    ])
                })
                .collect(),
        ),
        "skills" => (
            vec![s("Skill"), s("Attribute"), s("Used for")],
            Skill::ALL
                .iter()
                .map(|x| {
                    row(&[
                        link(&skill_id(*x), x.name()),
                        link(&attribute_id(x.attribute()), x.attribute().name()),
                        known
                            .briefs
                            .get(&skill_id(*x))
                            .cloned()
                            .unwrap_or_else(|| s(x.purpose())),
                    ])
                })
                .collect(),
        ),
        "weapons" => (
            vec![
                s("Weapon"),
                s("Damage"),
                s("Kind"),
                s("Hands"),
                s("Strike"),
                s("Weight"),
                s("Price"),
            ],
            ItemKind::ALL
                .iter()
                .filter_map(|k| Some((*k, k.def().weapon?)))
                .map(|(k, w)| {
                    row(&[
                        link(&item_id(k), &capital(k.name())),
                        w.damage.to_string(),
                        s(edge_name(w.edge)),
                        s(if w.two_handed { "2" } else { "1" }),
                        turns(w.turns_x100),
                        stones(k.def().weight),
                        k.def().price.to_string(),
                    ])
                })
                .collect(),
        ),
        "armour" => (
            vec![
                s("Piece"),
                s("Slot"),
                s("Armour"),
                s("Size"),
                s("Weight"),
                s("Price"),
            ],
            items_in("Armour and clothing")
                .into_iter()
                .chain([ItemKind::Shield])
                .map(|k| {
                    let d = k.def();
                    row(&[
                        link(&item_id(k), &capital(k.name())),
                        d.slots.first().map_or(s("-"), |x| s(x.name())),
                        match (d.armour, d.shield) {
                            (Some((_, a)), _) => a.to_string(),
                            (None, sh) if sh > 0 => format!("+{sh} Defence"),
                            _ => s("0"),
                        },
                        format!("{} by {}", d.size.0, d.size.1),
                        stones(d.weight),
                        d.price.to_string(),
                    ])
                })
                .collect(),
        ),
        "tools" | "light" | "supplies" | "containers" | "brews" | "ingredients" => {
            let group = match name {
                "tools" => "Tools",
                "light" => "Light",
                "supplies" => "Supplies",
                "containers" => "Containers",
                "brews" => "Brews and pots",
                _ => "Ingredients",
            };
            (
                vec![s("Item"), s("Size"), s("Weight"), s("Price")],
                items_in(group)
                    .into_iter()
                    .map(|k| {
                        let d = k.def();
                        row(&[
                            link(&item_id(k), &capital(k.name())),
                            format!("{} by {}", d.size.0, d.size.1),
                            stones(d.weight),
                            item_price(k),
                        ])
                    })
                    .collect(),
            )
        }
        "goods" => (
            vec![
                s("Good"),
                s("Size"),
                s("Weight"),
                s("Copper"),
                s("Bronze"),
                s("Silver"),
                s("Gold"),
            ],
            items_in("Grave goods")
                .into_iter()
                .map(|k| {
                    let d = k.def();
                    let worth = match d.makes {
                        Some((a, b, c, e)) => [a, b, c, e].map(|v| v.to_string()),
                        None => {
                            let p = d.price.to_string();
                            [p.clone(), s("-"), s("-"), s("-")]
                        }
                    };
                    let mut r = vec![
                        link(&item_id(k), &capital(k.name())),
                        format!("{} by {}", d.size.0, d.size.1),
                        stones(d.weight),
                    ];
                    r.extend(worth);
                    r
                })
                .collect(),
        ),
        "metals" => (
            vec![s("Metal"), s("To checks"), s("Price")],
            Material::ALL
                .iter()
                .filter_map(|m| data().materials.metals.iter().find(|r| r.id == *m))
                .map(|m| {
                    row(&[
                        capital(&m.name),
                        signed(m.modifier),
                        format!("{}% of iron", m.price_x10 * 10),
                    ])
                })
                .collect(),
        ),
        "conditions" => (
            vec![s("Condition"), s("To checks"), s("Price")],
            Condition::ALL
                .iter()
                .filter_map(|c| data().materials.conditions.iter().find(|r| r.id == *c))
                .map(|c| {
                    row(&[
                        capital(&c.name),
                        signed(c.modifier),
                        format!("{}% of average", c.price_x4 * 25),
                    ])
                })
                .collect(),
        ),
        "gems" => (
            vec![s("Stone"), s("Worth")],
            data()
                .materials
                .gems
                .iter()
                .map(|g| row(&[capital(&g.name), format!("{} silver", g.price)]))
                .collect(),
        ),
        "coins" => (
            vec![s("Coin"), s("Worth")],
            data()
                .materials
                .coins
                .iter()
                .map(|(m, tenths)| {
                    row(&[
                        capital(m.name()),
                        if *tenths >= 10 {
                            format!("{} silver", tenths / 10)
                        } else {
                            match tenths {
                                1 => "a tenth of a silver".to_string(),
                                t => format!("{t} tenths of a silver"),
                            }
                        },
                    ])
                })
                .collect(),
        ),
        "recipes" => (
            vec![s("Makes"), s("Skill"), s("Difficulty"), s("From")],
            recipes()
                .recipes
                .iter()
                .map(|r| {
                    let (k, n) = r.makes;
                    let what = if n > 1 {
                        format!("{n} {}", link(&item_id(k), &counted(k.name(), n)))
                    } else {
                        link(&item_id(k), k.name())
                    };
                    let needs: Vec<String> = r
                        .needs
                        .iter()
                        .map(|(k, n)| format!("{n} {}", link(&item_id(*k), &counted(k.name(), *n))))
                        .chain(r.trinket.then(|| s("a ring, brooch or arm ring")))
                        .collect();
                    row(&[
                        what,
                        link(&skill_id(r.skill), r.skill.name()),
                        difficulty_name(r.difficulty),
                        needs.join(", "),
                    ])
                })
                .collect(),
        ),
        "difficulties" => (
            vec![s("Difficulty"), s("Target")],
            crate::check::Difficulty::ALL
                .iter()
                .map(|d| row(&[difficulty_name(*d), d.target().to_string()]))
                .collect(),
        ),
        "ratings" => (
            vec![s("Rating"), s("On the sheet")],
            (rules::MIN_RATING..=rules::MAX_RATING)
                .map(|r| row(&[r.to_string(), capital(rules::skill_rating_name(r))]))
                .collect(),
        ),
        _ => return None,
    };
    Some(Block::Table { head, rows })
}

fn signed(v: i32) -> String {
    if v > 0 {
        format!("+{v}")
    } else {
        v.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_text(a: &Article) -> Vec<String> {
        let mut out = Vec::new();
        for b in &a.blocks {
            match b {
                Block::Quote(s) | Block::Heading(s) | Block::Para(s) => out.push(s.clone()),
                Block::List(l) => out.extend(l.iter().cloned()),
                Block::Facts(rows) => out.extend(rows.iter().map(|(_, v)| v.clone())),
                Block::Table { rows, .. } => out.extend(rows.iter().flatten().cloned()),
            }
        }
        out
    }

    #[test]
    fn it_loads() {
        assert!(codex().articles().len() > 100);
        assert_eq!(codex().home().title, "Encyclopedia");
    }

    #[test]
    fn every_creature_skill_attribute_and_item_has_an_article() {
        for k in ActorKind::CREATURES.iter() {
            assert!(
                codex().get(&creature_id(*k)).is_some(),
                "no article for {k:?}"
            );
        }
        for s in Skill::ALL {
            assert!(codex().get(&skill_id(s)).is_some(), "no article for {s:?}");
        }
        for a in Attribute::ALL {
            assert!(
                codex().get(&attribute_id(a)).is_some(),
                "no article for {a:?}"
            );
        }
        for k in ItemKind::ALL {
            assert!(codex().get(&item_id(*k)).is_some(), "no article for {k:?}");
        }
    }

    #[test]
    fn every_link_leads_somewhere() {
        for a in codex().articles() {
            for line in all_text(a) {
                for span in spans(&line) {
                    if let Span::Link { id, .. } = span {
                        assert!(
                            codex().get(&id).is_some(),
                            "{} links to {id}, which is not there",
                            a.id
                        );
                    }
                }
                assert!(
                    !line.contains("[[") && !line.contains("]]")
                        || spans(&line).iter().any(|s| matches!(s, Span::Link { .. })),
                    "{}: a broken link in {line}",
                    a.id
                );
            }
        }
    }

    #[test]
    fn every_article_is_in_the_index_once() {
        let listed: Vec<&str> = codex()
            .index()
            .into_iter()
            .flat_map(|(_, list)| list)
            .map(|a| a.id.as_str())
            .collect();
        for a in codex().articles() {
            let n = listed.iter().filter(|id| **id == a.id).count();
            assert_eq!(n, 1, "{} ({}) is listed {n} times", a.id, a.group);
        }
    }

    #[test]
    fn names_are_filled() {
        for a in codex().articles() {
            for line in all_text(a) {
                let bare = line.replace("[[", "").replace("]]", "");
                assert!(
                    !bare.contains('[') && !bare.contains('{'),
                    "{}: unfilled {line}",
                    a.id
                );
            }
        }
    }

    /// The tics of machine prose, which the encyclopedia is held free of.
    /// A reference work states what a thing does, plainly, and moves on.
    #[test]
    fn the_prose_reads_as_written_by_hand() {
        let tics = [
            "\u{2014}",
            " - ",
            "delve",
            "tapestry",
            "testament to",
            "it's worth noting",
            "it is worth noting",
            "worth mentioning",
            "in conclusion",
            "crucial",
            "vital ",
            "seamless",
            "robust",
            "plethora",
            "myriad",
            "embark",
            "navigate",
            "a must",
            "furthermore",
            "moreover",
            "additionally",
            "unleash",
            "game-changer",
            "elevate",
            "whether you're",
            "not only",
            "it's important",
            "it is important",
            "keep in mind",
            "pro tip",
            "journey",
            "ultimately",
            "in summary",
            "overall,",
            "essentially",
            "truly",
            "incredibly",
            "a wide array",
            "the realm of",
            "dive into",
            "!",
            "harness",
            "boasts",
            "nestled",
            "intricate",
            "landscape",
            "underscore",
            "pivotal",
            "foster",
            "showcase",
            "serves as a",
            "stands as",
            "remember that",
            "you'll want",
            "be sure to",
            "a variety of",
            "plays a role",
            "in order to",
        ];
        for a in codex().articles() {
            for line in all_text(a) {
                if matches!(a.blocks.first(), Some(Block::Quote(q)) if *q == line) {
                    continue;
                }
                let lower = line.to_lowercase();
                for tic in tics {
                    assert!(!lower.contains(tic), "{}: \"{tic}\" in: {line}", a.id);
                }
            }
        }
    }

    #[test]
    fn search_finds_by_title_first() {
        let found = codex().search("ghoul");
        assert_eq!(found[0].id, "ghoul");
        assert!(found.len() > 1, "other articles mention ghouls");
        assert!(codex().search("").is_empty());
    }

    #[test]
    fn links_show_their_title() {
        let s = spans("Beware the [[ghoul]], use [[melee]] or [[mace|a club]].");
        assert_eq!(
            s,
            vec![
                Span::Text("Beware the ".into()),
                Span::Link {
                    id: "ghoul".into(),
                    text: "ghoul".into()
                },
                Span::Text(", use ".into()),
                Span::Link {
                    id: "melee".into(),
                    text: "Melee".into()
                },
                Span::Text(" or ".into()),
                Span::Link {
                    id: "mace".into(),
                    text: "a club".into()
                },
                Span::Text(".".into()),
            ]
        );
    }

    #[test]
    fn stat_boxes_follow_the_data() {
        let ghoul = codex().get("ghoul").unwrap();
        let Some(Block::Facts(rows)) = ghoul.blocks.iter().find(|b| matches!(b, Block::Facts(_)))
        else {
            panic!("no stat box");
        };
        let stats = ActorKind::Ghoul.stats().unwrap();
        assert!(rows.contains(&("Hits".to_string(), stats.hits.to_string())));
        let sword = codex().get("sword").unwrap();
        assert!(sword
            .plain()
            .contains(&format!("{} silver in iron", ItemKind::Sword.def().price)));
        for (id, order) in [("wooden_mug", Fare::Mug), ("beer_skin", Fare::Beer)] {
            let price = silver(data().camp.fare[order as usize].tenths);
            assert!(codex()
                .get(id)
                .unwrap()
                .plain()
                .contains(&format!("{price} silver")));
        }
    }
}
