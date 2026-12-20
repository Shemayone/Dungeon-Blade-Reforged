//! The encyclopedia on F2: an index and a search box on the left, the
//! article on the right, and links between articles that a click
//! follows. The articles themselves come from `dungeon_core::codex`.

use dungeon_core::codex::{codex, spans, Article, Block, Kind, Span};
use godot::classes::control::{LayoutPreset, SizeFlags};
use godot::classes::{
    Control, HBoxContainer, IControl, InputEvent, InputEventKey, ItemList, Label, LineEdit,
    MarginContainer, PanelContainer, RichTextLabel, StyleBoxFlat, VBoxContainer,
};
use godot::global::Key;
use godot::prelude::*;

const GOLD: &str = "#fac36e";
const INK: &str = "#fbeccd";
const FAINT: &str = "#afc0b5";
const QUOTE: &str = "#d8c9a6";
const ROW: &str = "#1b3130";
const ROW_ALT: &str = "#142423";
const HEAD: &str = "#3a2a1a";
const TITLE_FONT: &str = "res://front/Jacquard24.ttf";

/// One line of the list on the left: a heading, or an article.
#[derive(Debug, Clone, PartialEq)]
enum Line {
    Heading,
    Article(String),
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
            "item_selected",
            &Callable::from_object_method(&self.to_gd(), "on_pick"),
        );
        left.add_child(&list);
        let mut hint = Label::new_alloc();
        hint.set_text("Type to search. Enter opens.\nBackspace: back. F2 or Escape: close.");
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
    fn on_pick(&mut self, index: i64) {
        if let Some(Line::Article(id)) = self.lines.get(index as usize).cloned() {
            self.show(&id, true);
        }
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

    /// Moves the selection to the next article up or down the list,
    /// over headings, and opens it.
    fn step(&mut self, by: i32) {
        let Some(list) = &self.list else { return };
        let now = list
            .get_selected_items()
            .as_slice()
            .first()
            .map_or(-1, |i| *i);
        let mut at = now;
        loop {
            at += by;
            if at < 0 || at as usize >= self.lines.len() {
                return;
            }
            if let Line::Article(id) = self.lines[at as usize].clone() {
                self.show(&id, true);
                return;
            }
        }
    }

    /// Lists the index, or what the search finds.
    fn fill_list(&mut self) {
        let query = self.search_text();
        let mut lines = Vec::new();
        let mut rows: Vec<(String, bool)> = Vec::new();
        if query.trim().is_empty() {
            for (heading, articles) in codex().index() {
                rows.push((heading.to_uppercase(), true));
                lines.push(Line::Heading);
                for a in articles {
                    rows.push((format!("  {}", a.title), false));
                    lines.push(Line::Article(a.id.clone()));
                }
            }
        } else {
            let found = codex().search(&query);
            rows.push((
                match found.len() {
                    0 => "NOTHING FOUND".to_string(),
                    1 => "1 ARTICLE".to_string(),
                    n => format!("{n} ARTICLES"),
                },
                true,
            ));
            lines.push(Line::Heading);
            for a in found {
                rows.push((format!("  {}", a.title), false));
                lines.push(Line::Article(a.id.clone()));
            }
        }
        let Some(list) = &mut self.list else { return };
        list.clear();
        for (i, (text, heading)) in rows.iter().enumerate() {
            list.add_item(text);
            if *heading {
                list.set_item_selectable(i as i32, false);
                list.set_item_custom_fg_color(i as i32, Color::from_html(GOLD).unwrap());
            }
        }
        self.lines = lines;
        self.mark_shown();
        // A search that finds one thing first shows it.
        if !query.trim().is_empty() {
            if let Some(Line::Article(id)) = self.lines.get(1).cloned() {
                if id != self.shown {
                    self.show(&id, true);
                }
            }
        }
    }

    /// Selects the article on show in the list, if it is there.
    fn mark_shown(&mut self) {
        let at = self
            .lines
            .iter()
            .position(|l| matches!(l, Line::Article(id) if *id == self.shown));
        let Some(list) = &mut self.list else { return };
        match at {
            Some(i) => {
                list.select(i as i32);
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
            None => list.deselect_all(),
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
        let text = render(article);
        if let Some(page) = &mut self.page {
            page.clear();
            page.parse_bbcode(&text);
            page.scroll_to_line(0);
        }
        self.mark_shown();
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

/// Where the article sits, as a line under its title.
fn trail(a: &Article) -> String {
    let what = match a.kind {
        Kind::Page => return String::new(),
        Kind::Creature => format!("[url=bestiary]Bestiary[/url] · {}", a.group),
        Kind::Attribute => "[url=attributes]Attributes[/url]".to_string(),
        Kind::Skill => format!("[url=skills]Skills[/url] · {} skill", a.group),
        Kind::Item => {
            let page = match a.group.as_str() {
                "Weapons" => "weapons",
                "Armour and clothing" => "armour",
                "Brews and pots" | "Ingredients" => "brewing",
                "Grave goods" => "grave_goods",
                _ => "tools",
            };
            format!("Items · [url={page}]{}[/url]", a.group)
        }
    };
    format!("[color={FAINT}][font_size=16]{what}[/font_size][/color]\n")
}

pub(crate) fn render(a: &Article) -> String {
    let mut out = format!(
        "[font={TITLE_FONT}][font_size=40][color={GOLD}]{}[/color][/font_size][/font]\n",
        escape(&a.title)
    );
    out += &trail(a);
    for block in &a.blocks {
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
