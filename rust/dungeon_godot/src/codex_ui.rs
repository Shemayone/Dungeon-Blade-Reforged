//! The encyclopedia on F2: an index and a search box on the left, the
//! article on the right, and links between articles that a click
//! follows. The chapters of the index fold, and the one being read is
//! open. The articles themselves come from `dungeon_core::codex`.

use std::collections::BTreeSet;

use dungeon_core::codex::{codex, item_of, school_page, spans, spell_of};
use dungeon_core::codex::{Article, Block, Kind, Span};
use godot::classes::control::{LayoutPreset, SizeFlags};
use godot::classes::{
    Control, HBoxContainer, IControl, InputEvent, InputEventKey, ItemList, Label, LineEdit,
    MarginContainer, PanelContainer, ResourceLoader, RichTextLabel, StyleBoxFlat, Texture2D,
    VBoxContainer,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

const GOLD: &str = "#fac36e";
const INK: &str = "#fbeccd";
const FAINT: &str = "#afc0b5";
const QUOTE: &str = "#d8c9a6";
const ROW: &str = "#1b3130";
const ROW_ALT: &str = "#142423";
const HEAD: &str = "#3a2a1a";
const TITLE_FONT: &str = "res://front/Jacquard24.ttf";

/// A chapter with no more articles than this shows all of them when it
/// opens. A longer one shows its groups, which open one by one.
const SHORT_CHAPTER: usize = 24;
/// How large a picture beside an article may be drawn, in pixels.
const PICTURE: f32 = 128.0;

/// One line of the list on the left.
#[derive(Debug, Clone, PartialEq)]
enum Line {
    /// How many articles a search found.
    Count,
    /// A chapter or a group, by its key in `open`. A click folds it.
    Fold(String),
    /// The name of a group in a short chapter.
    Label,
    Article(String),
}

/// The key a group is folded under. A chapter's is its title.
fn group_key(chapter: &str, group: &str) -> String {
    format!("{chapter}/{group}")
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct CodexUi {
    base: Base<Control>,
    search: Option<Gd<LineEdit>>,
    list: Option<Gd<ItemList>>,
    page: Option<Gd<RichTextLabel>>,
    /// What each row of the list stands for.
    lines: Vec<Line>,
    /// The chapters and groups that are unfolded.
    unfolded: BTreeSet<String>,
    /// Those of them opened to show the article being read. They fold
    /// again when the reading moves on.
    followed: Vec<String>,
    /// The article shown.
    shown: String,
    /// Articles read before it, for Backspace.
    back: Vec<String>,
}

#[godot_api]
impl IControl for CodexUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            search: None,
            list: None,
            page: None,
            lines: Vec::new(),
            unfolded: BTreeSet::new(),
            followed: Vec::new(),
            shown: String::new(),
            back: Vec::new(),
        }
    }

    fn ready(&mut self) {
        self.base_mut()
            .set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut dim = StyleBoxFlat::new_gd();
        dim.set_bg_color(Color::from_rgba8(8, 11, 11, 255));
        let mut panel = PanelContainer::new_alloc();
        panel.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        panel.add_theme_stylebox_override("panel", &dim);
        self.base_mut().add_child(&panel);

        let mut margin = MarginContainer::new_alloc();
        for side in ["left", "right", "top", "bottom"] {
            margin.add_theme_constant_override(&format!("margin_{side}"), 18);
        }
        panel.add_child(&margin);
        let mut columns = HBoxContainer::new_alloc();
        columns.add_theme_constant_override("separation", 18);
        margin.add_child(&columns);

        // The left: name, search, index.
        let mut left = VBoxContainer::new_alloc();
        left.set_custom_minimum_size(Vector2::new(300.0, 0.0));
        left.add_theme_constant_override("separation", 8);
        columns.add_child(&left);
        let mut name = Label::new_alloc();
        name.set_text("Encyclopedia");
        if let Ok(font) = try_load::<godot::classes::Font>(TITLE_FONT) {
            name.add_theme_font_override("font", &font);
        }
        name.add_theme_font_size_override("font_size", 34);
        name.add_theme_color_override("font_color", Color::from_html(GOLD).unwrap());
        left.add_child(&name);
        let mut search = LineEdit::new_alloc();
        search.set_placeholder("Search");
        search.set_clear_button_enabled(true);
        search.connect(
            "text_changed",
            &Callable::from_object_method(&self.to_gd(), "on_search"),
        );
        left.add_child(&search);
        let mut list = ItemList::new_alloc();
        list.set_v_size_flags(SizeFlags::EXPAND_FILL);
        list.set_focus_mode(godot::classes::control::FocusMode::NONE);
        list.connect(
            "item_clicked",
            &Callable::from_object_method(&self.to_gd(), "on_pick"),
        );
        left.add_child(&list);
        let mut hint = Label::new_alloc();
        hint.set_text("Type to search. Up and Down: next article.\nLeft and Right: fold and unfold.\nBackspace: back. F2 or Escape: close.");
        hint.add_theme_color_override("font_color", Color::from_html(FAINT).unwrap());
        hint.add_theme_font_size_override("font_size", 16);
        left.add_child(&hint);

        // The right: the article.
        let mut page = RichTextLabel::new_alloc();
        page.set_use_bbcode(true);
        page.set_h_size_flags(SizeFlags::EXPAND_FILL);
        page.set_v_size_flags(SizeFlags::EXPAND_FILL);
        page.set_selection_enabled(true);
        page.set_focus_mode(godot::classes::control::FocusMode::NONE);
        page.add_theme_color_override("default_color", Color::from_html(INK).unwrap());
        page.add_theme_constant_override("table_h_separation", 14);
        page.add_theme_constant_override("table_v_separation", 3);
        page.add_theme_constant_override("line_separation", 3);
        page.add_theme_font_size_override("normal_font_size", 20);
        page.connect(
            "meta_clicked",
            &Callable::from_object_method(&self.to_gd(), "on_link"),
        );
        columns.add_child(&page);

        self.search = Some(search);
        self.list = Some(list);
        self.page = Some(page);
        self.fill_list();
        let home = codex().home().id.clone();
        self.show(&home, false);
    }

    /// Keys reach the encyclopedia before the search box sees them, so
    /// the box keeps the letters and the screen keeps the rest.
    fn input(&mut self, event: Gd<InputEvent>) {
        if !self.base().is_visible() {
            return;
        }
        let Ok(key) = event.try_cast::<InputEventKey>() else {
            return;
        };
        if !key.is_pressed() {
            return;
        }
        let handled = self.key(key.get_keycode(), key.is_echo());
        if handled {
            if let Some(mut vp) = self.base().get_viewport() {
                vp.set_input_as_handled();
            }
        }
    }
}

#[godot_api]
impl CodexUi {
    #[func]
    fn on_search(&mut self, _text: GString) {
        self.fill_list();
    }

    #[func]
    fn on_pick(&mut self, index: i64, _at: Vector2, button: MouseButton) {
        if button != MouseButton::LEFT {
            return;
        }
        match self.lines.get(index as usize).cloned() {
            Some(Line::Article(id)) => self.show(&id, true),
            // The list is still handling the click, so it is filled
            // again only afterwards.
            Some(Line::Fold(key)) => {
                self.base_mut().call_deferred("toggle", &[key.to_variant()]);
            }
            _ => {}
        }
    }

    /// Folds a chapter or a group, or unfolds it.
    #[func]
    fn toggle(&mut self, key: GString) {
        let key = key.to_string();
        let unfold = !self.unfolded.contains(&key);
        self.fold(&key, unfold);
    }

    /// The chapters and groups that stand open, for the test scripts.
    #[func]
    pub fn unfolded(&self) -> GString {
        let all: Vec<&str> = self.unfolded.iter().map(String::as_str).collect();
        GString::from(all.join("; ").as_str())
    }

    #[func]
    fn on_link(&mut self, meta: Variant) {
        let id = meta.to_string();
        if codex().get(&id).is_some() {
            self.show(&id, true);
        }
    }

    /// The article on show, for the test scripts.
    #[func]
    pub fn shown(&self) -> GString {
        GString::from(self.shown.as_str())
    }

    /// Opens an article by its id, as a click on a link would. For the
    /// test scripts.
    #[func]
    pub fn open_article(&mut self, id: GString) -> bool {
        let id = id.to_string();
        if codex().get(&id).is_none() {
            return false;
        }
        self.show(&id, true);
        true
    }

    /// Types into the search box, for the test scripts.
    #[func]
    pub fn type_search(&mut self, text: GString) {
        if let Some(search) = &mut self.search {
            search.set_text(&text);
        }
        self.fill_list();
    }
}

impl CodexUi {
    /// Shows the screen at the article last read, with the search box
    /// ready for typing.
    pub fn open(&mut self) {
        self.base_mut().set_visible(true);
        if let Some(search) = &mut self.search {
            search.grab_focus();
        }
    }

    pub fn close(&mut self) {
        if let Some(search) = &mut self.search {
            search.release_focus();
        }
        self.base_mut().set_visible(false);
    }

    /// What a key does here. False lets it through to the search box.
    fn key(&mut self, key: Key, echo: bool) -> bool {
        match key {
            Key::F2 | Key::ESCAPE if !echo => {
                self.close();
                true
            }
            Key::UP | Key::DOWN => {
                self.step(if key == Key::UP { -1 } else { 1 });
                true
            }
            Key::ENTER | Key::KP_ENTER => {
                if let Some(Line::Article(id)) = self.selected_line() {
                    self.show(&id, true);
                }
                true
            }
            // In the search box they move the cursor.
            Key::LEFT | Key::RIGHT if self.search_text().is_empty() => {
                let chapter = codex()
                    .get(&self.shown)
                    .and_then(|a| codex().place(a))
                    .map(|(chapter, _)| chapter);
                if let Some(chapter) = chapter {
                    self.fold(chapter, key == Key::RIGHT);
                }
                true
            }
            Key::PAGEUP | Key::PAGEDOWN => {
                if let Some(page) = &mut self.page {
                    if let Some(mut bar) = page.get_v_scroll_bar() {
                        let by = bar.get_page() * 0.9;
                        let to = bar.get_value() + if key == Key::PAGEUP { -by } else { by };
                        bar.set_value(to);
                    }
                }
                true
            }
            Key::BACKSPACE if self.search_text().is_empty() => {
                if let Some(id) = self.back.pop() {
                    self.show(&id, false);
                }
                true
            }
            _ => false,
        }
    }

    fn search_text(&self) -> String {
        self.search
            .as_ref()
            .map_or(String::new(), |s| s.get_text().to_string())
    }

    fn selected_line(&self) -> Option<Line> {
        let list = self.list.as_ref()?;
        let picked = list.get_selected_items();
        let i = picked.as_slice().first().copied()?;
        self.lines.get(i as usize).cloned()
    }

    /// Opens the next article up or down: of those found by a search, or
    /// of the whole index, folded or not.
    fn step(&mut self, by: i32) {
        let ids: Vec<String> = if self.search_text().trim().is_empty() {
            codex().in_order().iter().map(|a| a.id.clone()).collect()
        } else {
            self.lines
                .iter()
                .filter_map(|l| match l {
                    Line::Article(id) => Some(id.clone()),
                    _ => None,
                })
                .collect()
        };
        let to = match ids.iter().position(|id| *id == self.shown) {
            Some(at) => at as i32 + by,
            None => 0,
        };
        if let Some(id) = usize::try_from(to).ok().and_then(|i| ids.get(i)) {
            self.show(id, true);
        }
    }

    /// Folds or unfolds a chapter or group, and leaves the list where it
    /// was scrolled to.
    fn fold(&mut self, key: &str, unfold: bool) {
        // What the player opens stays open.
        self.followed.retain(|k| k != key);
        let changed = if unfold {
            self.unfolded.insert(key.to_string())
        } else {
            self.unfolded.remove(key)
        };
        if changed {
            self.fill_list();
        }
    }

    /// Unfolds the index down to an article.
    fn reveal(&mut self, article: &Article) {
        let Some((chapter, group)) = codex().place(article) else {
            return;
        };
        let path = [chapter.to_string(), group_key(chapter, group)];
        let mut changed = false;
        for key in std::mem::take(&mut self.followed) {
            if path.contains(&key) {
                self.followed.push(key);
            } else {
                changed |= self.unfolded.remove(&key);
            }
        }
        for key in path {
            if self.unfolded.insert(key.clone()) {
                self.followed.push(key);
                changed = true;
            }
        }
        if changed {
            self.fill_list();
        }
    }

    /// Lists the index, or what the search finds.
    fn fill_list(&mut self) {
        let query = self.search_text();
        let mut rows: Vec<(String, Line)> = Vec::new();
        let article = |rows: &mut Vec<(String, Line)>, a: &Article, inset: &str| {
            rows.push((format!("{inset}{}", a.title), Line::Article(a.id.clone())));
        };
        if query.trim().is_empty() {
            for chapter in codex().index() {
                let open = self.unfolded.contains(chapter.title);
                rows.push((
                    format!("{} {}", sign(open), chapter.title.to_uppercase()),
                    Line::Fold(chapter.title.to_string()),
                ));
                if !open {
                    continue;
                }
                let short = chapter.len() <= SHORT_CHAPTER;
                for (group, articles) in &chapter.groups {
                    if chapter.groups.len() == 1 {
                        articles.iter().for_each(|a| article(&mut rows, a, "    "));
                        continue;
                    }
                    let key = group_key(chapter.title, group);
                    let open = short || self.unfolded.contains(&key);
                    if short {
                        rows.push((format!("    {group}"), Line::Label));
                    } else {
                        rows.push((
                            format!("  {} {group} ({})", sign(open), articles.len()),
                            Line::Fold(key),
                        ));
                    }
                    if open {
                        articles
                            .iter()
                            .for_each(|a| article(&mut rows, a, "        "));
                    }
                }
            }
        } else {
            let found = codex().search(&query);
            let count = match found.len() {
                0 => "NOTHING FOUND".to_string(),
                1 => "1 ARTICLE".to_string(),
                n => format!("{n} ARTICLES"),
            };
            rows.push((count, Line::Count));
            found.iter().for_each(|a| article(&mut rows, a, "  "));
        }
        let Some(list) = &mut self.list else { return };
        let scrolled = list.get_v_scroll_bar().map_or(0.0, |bar| bar.get_value());
        list.clear();
        for (i, (text, line)) in rows.iter().enumerate() {
            let i = i as i32;
            list.add_item(text);
            let colour = match line {
                Line::Article(_) => continue,
                Line::Count => GOLD,
                Line::Fold(key) if !key.contains('/') => GOLD,
                Line::Fold(_) | Line::Label => FAINT,
            };
            list.set_item_selectable(i, false);
            list.set_item_custom_fg_color(i, Color::from_html(colour).unwrap());
        }
        self.lines = rows.into_iter().map(|(_, line)| line).collect();
        if let Some(mut bar) = list.get_v_scroll_bar() {
            bar.set_value(scrolled);
        }
        if query.trim().is_empty() {
            self.mark_shown(false);
            return;
        }
        self.mark_shown(true);
        // A search shows the best of what it finds.
        if let Some(Line::Article(id)) = self.lines.get(1).cloned() {
            if id != self.shown {
                self.show(&id, true);
            }
        }
    }

    /// Selects the article on show in the list, if it is there, and
    /// scrolls to it if asked.
    fn mark_shown(&mut self, scroll: bool) {
        let at = self
            .lines
            .iter()
            .position(|l| matches!(l, Line::Article(id) if *id == self.shown));
        let Some(list) = &mut self.list else { return };
        let Some(i) = at else {
            list.deselect_all();
            return;
        };
        list.select(i as i32);
        if !scroll {
            return;
        }
        // The first rows are in view when the list is at its top;
        // scrolling to them would hide the heading above.
        if i < 8 {
            if let Some(mut bar) = list.get_v_scroll_bar() {
                bar.set_value(0.0);
            }
        } else {
            list.ensure_current_is_visible();
        }
    }

    fn show(&mut self, id: &str, remember: bool) {
        let Some(article) = codex().get(id) else {
            return;
        };
        if remember && !self.shown.is_empty() && self.shown != id {
            self.back.push(self.shown.clone());
            if self.back.len() > 64 {
                self.back.remove(0);
            }
        }
        self.shown = id.to_string();
        let text = render(article, picture(article).as_deref());
        if let Some(page) = &mut self.page {
            page.clear();
            page.parse_bbcode(&text);
            page.scroll_to_line(0);
        }
        if self.search_text().trim().is_empty() {
            self.reveal(article);
        }
        self.mark_shown(true);
    }
}

/// The mark before a chapter or group that folds.
fn sign(open: bool) -> char {
    if open {
        '\u{2212}'
    } else {
        '+'
    }
}

// ---------------------------------------------------------------------
// BBCode.

fn escape(s: &str) -> String {
    s.replace('[', "[lb]")
}

/// A line of article text with its links made clickable.
fn line(s: &str) -> String {
    let mut out = String::new();
    for span in spans(s) {
        match span {
            Span::Text(t) => out += &escape(&t),
            Span::Link { id, text } => {
                out += &format!("[url={id}][color={GOLD}]{}[/color][/url]", escape(&text))
            }
        }
    }
    out
}

/// The page that introduces the articles of a kind and group, with the
/// words for the link to it.
fn parent(a: &Article) -> Option<(&'static str, &'static str)> {
    Some(match a.kind {
        Kind::Page => return None,
        Kind::Creature => ("bestiary", "Bestiary"),
        Kind::Attribute => ("attributes", "Attributes"),
        Kind::Skill => ("skills", "Skills"),
        Kind::Spell => (school_page(spell_of(a)?.def().school), "Magic"),
        Kind::Rite => ("rites", "Magic"),
        Kind::Item => (
            match a.group.as_str() {
                "Weapons" => "weapons",
                "Armour and clothing" => "armour",
                "Brews and pots" | "Ingredients" => "brewing",
                "Grave goods" => "grave_goods",
                _ => "tools",
            },
            "Items",
        ),
    })
}

/// Where the article sits, as a line under its title.
fn trail(a: &Article) -> String {
    let what = match (a.kind, parent(a)) {
        (Kind::Attribute, Some((page, words))) => format!("[url={page}]{words}[/url]"),
        // The group has a page of its own.
        (Kind::Spell | Kind::Rite | Kind::Item, Some((page, words))) => {
            format!("{words} \u{b7} [url={page}]{}[/url]", a.group)
        }
        (_, Some((page, words))) => format!("[url={page}]{words}[/url] \u{b7} {}", a.group),
        (_, None) => match codex().place(a) {
            Some((chapter, group)) if chapter != group => format!("{chapter} \u{b7} {group}"),
            Some((chapter, _)) => chapter.to_string(),
            None => return String::new(),
        },
    };
    format!("[color={FAINT}][font_size=16]{what}[/font_size][/color]\n")
}

/// The picture of the creature or item an article is about.
fn picture(a: &Article) -> Option<String> {
    let there = |path: &str| ResourceLoader::singleton().exists(path);
    match a.kind {
        // The first frame of the strip the creature is drawn from.
        Kind::Creature => {
            let file = match a.id.as_str() {
                "grave_mold_patch" => "grave_mold",
                id => id,
            };
            let path = crate::art::res_path(&format!("creatures/{file}"));
            if !there(&path) {
                return None;
            }
            // Frames are square. The Wyrm's are larger than the rest, and it
            // may take more of the page: whole steps keep the pixels square.
            let side = try_load::<Texture2D>(&path).ok()?.get_size().y;
            let shown = side * (PICTURE / side).ceil();
            Some(format!(
                "[img width={shown} height={shown} region=0,0,{side},{side}]{path}[/img]"
            ))
        }
        Kind::Item => {
            let kind = item_of(a)?;
            if let Some(frame) = crate::art::kit_frame(kind) {
                let left = frame * 32;
                return Some(format!(
                    "[img width=96 height=96 region={left},0,32,32]res://art/ui/kit.png[/img]"
                ));
            }
            let path = format!("res://art/{}.png", crate::art::pack_picture(kind));
            if !there(&path) {
                return None;
            }
            let size = try_load::<Texture2D>(&path).ok()?.get_size();
            // Whole steps keep the pixels square.
            let scale = (PICTURE / size.x.max(size.y)).floor().clamp(1.0, 4.0);
            Some(format!(
                "[img width={} height={}]{path}[/img]",
                size.x * scale,
                size.y * scale
            ))
        }
        _ => None,
    }
}

/// The article as BBCode, with its picture beside the opening quote.
fn render(a: &Article, picture: Option<&str>) -> String {
    let mut out = format!(
        "[font={TITLE_FONT}][font_size=40][color={GOLD}]{}[/color][/font_size][/font]\n",
        escape(&a.title)
    );
    out += &trail(a);
    let mut blocks = a.blocks.as_slice();
    if let Some(picture) = picture {
        let mut beside = String::new();
        if let [Block::Quote(q), rest @ ..] = blocks {
            beside = format!("[color={QUOTE}]\u{201c}{}\u{201d}[/color]", escape(q));
            blocks = rest;
        }
        out += &format!(
            "\n[table=2][cell padding=0,0,12,0]{picture}[/cell][cell expand=1]{beside}[/cell][/table]\n"
        );
    }
    for block in blocks {
        match block {
            Block::Quote(q) => {
                out += &format!(
                    "\n[indent][color={QUOTE}]\u{201c}{}\u{201d}[/color][/indent]\n",
                    escape(q)
                );
            }
            Block::Facts(rows) => {
                out += "\n[table=2]";
                for (n, (k, v)) in rows.iter().enumerate() {
                    let bg = if n % 2 == 0 { ROW } else { ROW_ALT };
                    out += &format!(
                        "[cell bg={bg} padding=6,1,10,1][color={FAINT}]{}[/color][/cell][cell bg={bg} padding=6,1,10,1]{}[/cell]",
                        escape(k),
                        line(v)
                    );
                }
                out += "[/table]\n";
            }
            Block::Heading(h) => {
                out += &format!(
                    "\n[font={TITLE_FONT}][font_size=28][color={GOLD}]{}[/color][/font_size][/font]\n",
                    escape(h)
                );
            }
            Block::Para(p) => {
                out += &format!("\n{}\n", line(p));
            }
            Block::List(items) => {
                out += "\n[ul]";
                for (n, i) in items.iter().enumerate() {
                    if n > 0 {
                        out += "\n";
                    }
                    out += &line(i);
                }
                out += "[/ul]\n";
            }
            Block::Table { head, rows } => {
                out += &format!("\n[table={}]", head.len());
                for h in head {
                    out += &format!(
                        "[cell bg={HEAD} padding=6,2,6,2][color={GOLD}]{}[/color][/cell]",
                        escape(h)
                    );
                }
                for (n, r) in rows.iter().enumerate() {
                    let bg = if n % 2 == 0 { ROW } else { ROW_ALT };
                    for c in r {
                        out += &format!("[cell bg={bg} padding=6,1,6,1]{}[/cell]", line(c));
                    }
                }
                out += "[/table]\n";
            }
        }
    }
    out
}
