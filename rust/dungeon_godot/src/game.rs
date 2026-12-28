//! The main scene node: owns the world, draws the map and handles input.

use dungeon_core::look::Look;
use dungeon_core::{bushcraft, camp_life::Deed, ritual::RitualAction, spells};
use dungeon_core::{
    Action, ActorId, ActorKind, Background, Blow, Character, ContainerId, Dir8, Event, GridPos,
    Interaction, InteractionTarget, Job, MoundState, OpenState, Sound, State, StructureKind,
    Trader, World,
};
use godot::classes::{
    Camera2D, CanvasItem, CanvasLayer, INode2D, InputEvent, InputEventKey, InputEventMouseButton,
    Label, Node2D, Time,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

use crate::art::{Art, Pose, WYRM_TILES};
use crate::audio::{sound_id, Audio, Place};
use crate::camp_ui::{self, CampUi};
use crate::chunk::{self, Chunk};
use crate::codex_ui::CodexUi;
use crate::context_ui::{ContextUi, Line, Pick};
use crate::creation_ui::CreationUi;
use crate::dialogue_ui::DialogueUi;
use crate::feedback::Feedback;
use crate::figure;
use crate::hud_ui::HudUi;
use crate::inventory_ui::{self, InventoryUi};
use crate::leads_ui::LeadsPage;
use crate::map_ui::{MapData, MapUi, Pin, PinKind};
use crate::menu_ui::{Entry, MenuUi};
use crate::options_ui::{OptionsUi, Outcome};
use crate::pages::{self, PageUi};
use crate::paint::{self, TILE};
use crate::region_ui::{RegionData, RegionUi, Spot};
use crate::settings::Settings;
use crate::status_ui::StatusUi;

/// Rows of the log: with nothing over it, over a trader's list, and under
/// the pack.
const LOG_LINES: usize = 9;
const LOG_BY_LIST: usize = 4;
const LOG_BY_PACK: usize = 3;

#[derive(GodotClass)]
#[class(base=Node2D)]
pub struct Game {
    base: Base<Node2D>,
    pub(crate) world: World,
    pub(crate) art: Art,
    pub(crate) anim_time: f64,
    feedback: Feedback,
    approach: crate::approach::Approach,
    guard: crate::approach::Approach,
    /// Full playback of the last action, only for the practice probes.
    probe_trace: Option<Vec<Event>>,
    /// The worn thing the looter has been asked once about selling.
    sale_asked: Option<dungeon_core::ItemId>,
    /// Storage (a chest) currently shown next to the inventory, and where
    /// it stands.
    pub(crate) open_storage: Option<(ContainerId, GridPos)>,
    /// The pack screen came up by itself to show `open_storage`, and
    /// goes away with it. False once the looter opens the pack.
    pack_for_storage: bool,
    camera: Option<Gd<Camera2D>>,
    /// The window a right click opens.
    context: Option<Gd<ContextUi>>,
    /// What the looter has looked into on this ground, so that the Use key
    /// can pass over what they know to be empty.
    looked_into: std::collections::HashSet<dungeon_core::ContainerId>,
    /// A walk ordered by a click on the ground says nothing of setting out
    /// and arriving.
    quiet_walk: bool,
    clicked: bool,
    choosing_dig: bool,
    aim: Option<(Action, GridPos, Option<GridPos>)>,
    log_label: Option<Gd<godot::classes::RichTextLabel>>,
    status_label: Option<Gd<Label>>,
    /// How far the longest line of the log on show reaches.
    log_reach: f32,
    /// How many rows it was given when it was last written.
    log_rows: usize,
    sheet_page: Option<Gd<PageUi>>,
    help_page: Option<Gd<PageUi>>,
    sheet_panel: Option<Gd<godot::classes::PanelContainer>>,
    inventory: Option<Gd<InventoryUi>>,
    hud: Option<Gd<HudUi>>,
    /// The icons of what the looter is under, and the list of them.
    states: Option<Gd<StatusUi>>,
    creation: Option<Gd<CreationUi>>,
    main_menu: Option<Gd<MenuUi>>,
    options: Option<Gd<OptionsUi>>,
    /// What the player set: keys, text, colours, window, sound, hints.
    pub(crate) settings: Settings,
    /// Each bus's volume as the layout sets it.
    base_db: Vec<(String, f32)>,
    theme: Option<Gd<godot::classes::Theme>>,
    /// The list of the camp trader the looter is dealing with.
    pub(crate) camp: Option<Gd<CampUi>>,
    pub(crate) trade: Option<Gd<crate::trade_ui::TradeUi>>,
    dialogue: Option<Gd<DialogueUi>>,
    /// The map of the level, over everything while it is open.
    map: Option<Gd<MapUi>>,
    /// The map of the barrow country at the camp's signpost.
    region_map: Option<Gd<RegionUi>>,
    /// The next signpost is taken without the map, for the test scripts.
    qa_whole_walk: bool,
    /// Words being chosen for a chalk mark.
    chalking: Option<String>,
    /// The list on the screen is what can be told to the hired hands.
    ordering: bool,
    /// The list on screen is the rites the looter knows.
    riting: bool,
    /// The second page of Z holds ritual supplies.
    ritual_kit: bool,
    /// Only the archived rite practice cases select the old action list.
    qa_old_rites: bool,
    /// The journal is up on the list screen.
    journaling: bool,
    /// And of its two pages, the leads.
    leads_page: bool,
    /// The list is what can be gathered, used and made.
    crafting: bool,
    /// The ground as it was last drawn, by level and place in the grid
    /// of chunks, each with a hash of what its tiles looked like.
    chunks: std::collections::HashMap<(usize, i32, i32), (Gd<Chunk>, u64)>,
    /// Something may have changed the look of the ground.
    ground_stale: bool,
    lighting: Option<crate::lighting::Lighting>,
    shadows: Option<Gd<crate::shadows::Shadows>>,
    mist: Option<crate::mist::Mist>,
    sky: Option<crate::sky::Sky>,
    airs: crate::airs::Airs,
    pub(crate) dog: crate::dog::DogView,
    pub(crate) beasts: crate::beasts::BeastViews,
    foreground: Option<Gd<Node2D>>,
    /// New looters wake in the field, not in camp: for the test scripts
    /// that go straight to a barrow.
    field_start: bool,
    /// The trail leads to the practice field.
    practice: bool,
    /// The game is one field alone, of the scripts' choosing, with no
    /// region round it.
    lone: bool,
    /// The looter being made follows one who died: they wake in the
    /// same camp, in the world as it stands.
    heir: bool,
    /// The heir being made takes the tent of a looter who retired.
    retiring: bool,
    /// The world about to be made forgives a looter who goes down.
    pub(crate) forgiving_start: bool,
    /// The look picked for the looter about to be made.
    pub(crate) chosen_look: Option<Look>,
    /// The ring of the region the next field is made in.
    ring: String,
    /// The kind of field a lone game is made as.
    profile: String,
    /// The main menu is up.
    in_menu: bool,
    /// Where the game is saved.
    save_dir: std::path::PathBuf,
    /// The turn of the last save made while playing.
    saved_turn: u64,
    /// The session so far, kept in debug builds for bug reports.
    replay: Option<dungeon_core::save::Replay>,
    /// False while the looter is still being created.
    pub(crate) playing: bool,
    seed: u64,
    messages: Vec<String>,
    hover: Option<(i32, i32)>,
    /// How close the map is seen, and what was asked for: the nearest
    /// step that shows figures even (`zoom.rs`) depends on the window.
    zoom: f32,
    zoom_wish: f32,
    /// The creature the attack keys go for.
    target: Option<ActorId>,
    death_panel: Option<Gd<godot::classes::PanelContainer>>,
    help_panel: Option<Gd<godot::classes::PanelContainer>>,
    /// The encyclopedia, on F2.
    codex: Option<Gd<CodexUi>>,
    death_page: Option<Gd<PageUi>>,
    /// The story's ending, once reached: its picture and its words.
    ending_panel: Option<Gd<godot::classes::PanelContainer>>,
    ending_picture: Option<Gd<godot::classes::HBoxContainer>>,
    ending_page: Option<Gd<PageUi>>,
    audio: Audio,
    /// Moves are careful steps while this is on.
    sneaking: bool,
    /// Steps are running steps until this is turned off.
    running: bool,
    /// Choices offered by the Use key, waiting for a number.
    choices: Vec<(InteractionTarget, Interaction)>,
    /// When more is in reach than one list holds, the Use key asks
    /// which thing first: what can be done with each, and its side.
    choice_groups: Vec<(Vec<(InteractionTarget, Interaction)>, &'static str)>,
    /// When the last sound of long work was played, so that work run
    /// fast is not a wall of noise.
    work_sound_at: f64,
    /// The field of a new looter, while it is being made.
    making: Option<Making>,
    front: Option<Gd<godot::classes::Control>>,
}

/// A field being made on another thread, and who it is for.
struct Making {
    handle: std::thread::JoinHandle<World>,
    /// What the generator is doing now.
    stage: std::sync::Arc<std::sync::Mutex<&'static str>>,
    name: String,
    character: Character,
    background: Option<Background>,
}

#[godot_api]
impl INode2D for Game {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            world: World::empty(0),
            art: Art::default(),
            anim_time: 0.0,
            feedback: Feedback::default(),
            approach: Default::default(),
            guard: Default::default(),
            probe_trace: None,
            sale_asked: None,
            open_storage: None,
            pack_for_storage: false,
            camera: None,
            context: None,
            looked_into: Default::default(),
            quiet_walk: false,
            clicked: false,
            choosing_dig: false,
            aim: None,
            log_label: None,
            status_label: None,
            hud: None,
            states: None,
            log_reach: 0.0,
            log_rows: 0,
            sheet_page: None,
            help_page: None,
            sheet_panel: None,
            inventory: None,
            creation: None,
            main_menu: None,
            options: None,
            settings: Settings::default(),
            base_db: Vec::new(),
            theme: None,
            camp: None,
            trade: None,
            dialogue: None,
            field_start: false,
            practice: false,
            lone: false,
            heir: false,
            forgiving_start: false,
            chosen_look: None,
            retiring: false,
            ring: "near".to_string(),
            profile: "maze_field".to_string(),
            map: None,
            region_map: None,
            qa_whole_walk: false,
            chalking: None,
            ordering: false,
            riting: false,
            ritual_kit: false,
            qa_old_rites: false,
            journaling: false,
            leads_page: false,
            crafting: false,
            chunks: std::collections::HashMap::new(),
            ground_stale: true,
            lighting: None,
            shadows: None,
            mist: None,
            sky: None,
            airs: Default::default(),
            dog: Default::default(),
            beasts: Default::default(),
            foreground: None,
            in_menu: true,
            save_dir: std::path::PathBuf::new(),
            saved_turn: 0,
            replay: None,
            playing: false,
            seed: 0,
            messages: Vec::new(),
            hover: None,
            zoom: 2.0,
            zoom_wish: 2.0,
            target: None,
            death_panel: None,
            help_panel: None,
            codex: None,
            death_page: None,
            ending_panel: None,
            ending_picture: None,
            ending_page: None,
            audio: Audio::default(),
            sneaking: false,
            running: false,
            choices: Vec::new(),
            choice_groups: Vec::new(),
            work_sound_at: -1.0,
            making: None,
            front: None,
        }
    }

    fn ready(&mut self) {
        // An exported build cannot be told which scene to start, so a
        // scripted run (`-- --scenario=NAME`) on one starts here and goes
        // over to the smoke runner, which then makes a game of its own.
        if self.hands_over_to_the_runner() {
            return;
        }
        let seed = Time::singleton().get_unix_time_from_system().to_bits()
            ^ Time::singleton().get_ticks_usec();
        // `-- --seed=N` after the Godot arguments fixes the world, for
        // tests and for reporting bugs.
        let seed = godot::classes::Os::singleton()
            .get_cmdline_user_args()
            .as_slice()
            .iter()
            .find_map(|a| a.to_string().strip_prefix("--seed=")?.parse().ok())
            .unwrap_or(seed);
        self.seed = seed;
        // Keep this folder across releases from 0.86 onward. Earlier worlds
        // stay in user://save. Tests can still pass `-- --save=<folder>`.
        let user_dir = godot::classes::ProjectSettings::singleton()
            .globalize_path("user://save-v0.86")
            .to_string();
        self.save_dir = godot::classes::Os::singleton()
            .get_cmdline_user_args()
            .as_slice()
            .iter()
            .find_map(|a| Some(a.to_string().strip_prefix("--save=")?.to_string()))
            .unwrap_or(user_dir)
            .into();
        self.world = World::new_demo(seed);
        self.art = Art::load();
        let mut shadows = crate::shadows::Shadows::new_alloc();
        shadows.set_name("Shadows");
        shadows.set_z_index(-1);
        shadows.hide();
        self.base_mut().add_child(&shadows);
        self.shadows = Some(shadows);

        if let Some(sky) = crate::sky::Sky::new(&self.art) {
            self.base_mut().add_child(&sky.layer);
            self.sky = Some(sky);
        }
        // Mist covers every figure. Only interface marks and combat feedback sit above it.
        if let Some(mist) = crate::mist::Mist::new(&self.art) {
            self.base_mut().add_child(&mist.layer);
            self.mist = Some(mist);
        }
        let mut foreground = Node2D::new_alloc();
        foreground.set_name("Foreground");
        foreground.set_use_parent_material(true);
        foreground.connect(
            "draw",
            &Callable::from_object_method(&self.to_gd(), "draw_foreground"),
        );
        self.base_mut().add_child(&foreground);
        self.foreground = Some(foreground);
        self.audio = Audio::new();
        for node in self.audio.nodes() {
            self.base_mut().add_child(&node);
        }

        let mut camera = Camera2D::new_alloc();
        camera.set_position(self.player_pixel_center());
        camera.set_zoom(Vector2::splat(self.zoom));
        self.base_mut().add_child(&camera);
        camera.make_current();
        camera.reset_smoothing();
        camera.set_position_smoothing_enabled(true);
        camera.set_position_smoothing_speed(8.0);
        self.camera = Some(camera);

        let mut hud = CanvasLayer::new_alloc();
        self.base_mut().add_child(&hud);

        let theme = load::<godot::classes::Theme>("res://front/retro.tres");
        // The bars, the hands and the minimap lie under every panel.
        let mut bars = HudUi::new_alloc();
        bars.set_theme(&theme);
        bars.bind_mut().game = Some(self.to_gd());
        bars.set_position(Vector2::ZERO);
        bars.set_size(crate::front::SIZE);
        bars.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        hud.add_child(&bars);
        self.hud = Some(bars);
        // The small status strip leaves the map visible underneath.
        let mut backing = godot::classes::StyleBoxFlat::new_gd();
        backing.set_bg_color(Color::from_rgba8(10, 10, 10, 216));
        backing.set_content_margin_all(8.0);
        // Two lines end above the bars.
        backing.set_content_margin(godot::builtin::Side::TOP, 4.0);
        backing.set_content_margin(godot::builtin::Side::BOTTOM, 4.0);
        let mut status_panel = godot::classes::PanelContainer::new_alloc();
        status_panel.set_theme(&theme);
        status_panel.set_position(Vector2::new(6.0, 4.0));
        status_panel.add_theme_stylebox_override("panel", &backing);
        status_panel.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        let status = Label::new_alloc();
        status_panel.add_child(&status);
        hud.add_child(&status_panel);
        self.status_label = Some(status);

        // Rich text, so that what a ghost says can have a colour of its
        // own. It takes no clicks: the ground under it is still ground.
        let mut log = godot::classes::RichTextLabel::new_alloc();
        log.set_theme(&theme);
        log.set_anchors_preset(godot::classes::control::LayoutPreset::BOTTOM_LEFT);
        log.set_position(Vector2::new(12.0, -236.0));
        log.set_size(Vector2::new(1240.0, 226.0));
        log.set_use_bbcode(true);
        log.set_scroll_active(false);
        log.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        log.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
        log.set_vertical_alignment(godot::global::VerticalAlignment::BOTTOM);
        // Dark edges to the letters, so they read over grass and stone.
        log.add_theme_constant_override("outline_size", 6);
        log.add_theme_color_override("font_outline_color", Color::from_rgba8(8, 6, 6, 255));
        hud.add_child(&log);
        self.log_label = Some(log);

        let mut inventory = InventoryUi::new_alloc();
        inventory.set_theme(&theme);
        inventory.bind_mut().game = Some(self.to_gd());
        inventory.set_position(Vector2::new(12.0, 106.0));
        inventory.set_visible(false);
        hud.add_child(&inventory);
        self.inventory = Some(inventory);

        // The icons stay in sight over the pack and the sheet.
        let mut states = StatusUi::new_alloc();
        states.set_theme(&theme);
        states.bind_mut().game = Some(self.to_gd());
        states.set_size(crate::front::SIZE);
        states.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
        states.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        hud.add_child(&states);
        self.states = Some(states);

        let mut camp = CampUi::new_alloc();
        camp.set_theme(&theme);
        camp.bind_mut().game = Some(self.to_gd());
        camp.set_position(camp_ui::PLACE);
        camp.set_size(camp_ui::SIZE);
        camp.set_visible(false);
        hud.add_child(&camp);
        self.camp = Some(camp);

        let mut trade = crate::trade_ui::TradeUi::new_alloc();
        trade.set_theme(&theme);
        trade.bind_mut().game = Some(self.to_gd());
        trade.set_position((Vector2::new(1280.0, 720.0) - crate::trade_ui::SIZE) / 2.0);
        trade.set_size(crate::trade_ui::SIZE);
        trade.set_visible(false);
        hud.add_child(&trade);
        self.trade = Some(trade);

        // The character sheet: a panel in the top right corner that grows
        // leftward and downward to fit its page. A trader's window may be up
        // when it is called for, so it lies over that.
        let mut sheet_panel = godot::classes::PanelContainer::new_alloc();
        sheet_panel.set_theme(&theme);
        sheet_panel.set_anchors_preset(godot::classes::control::LayoutPreset::TOP_RIGHT);
        sheet_panel.set_h_grow_direction(godot::classes::control::GrowDirection::BEGIN);
        sheet_panel.set_position(Vector2::new(-12.0, 64.0));
        sheet_panel.set_visible(false);
        self.sheet_page = Some(self.page_in(&mut sheet_panel));
        hud.add_child(&sheet_panel);
        self.sheet_panel = Some(sheet_panel);

        let mut map = MapUi::new_alloc();
        map.set_theme(&theme);
        map.bind_mut().game = Some(self.to_gd());
        map.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        map.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
        map.set_visible(false);
        hud.add_child(&map);
        self.map = Some(map);

        let mut context = ContextUi::new_alloc();
        context.set_theme(&theme);
        context.bind_mut().game = Some(self.to_gd());
        context.set_size(crate::front::SIZE);
        context.set_visible(false);
        // On the HUD layer so the camera zoom does not scale it.
        hud.add_child(&context);
        self.context = Some(context);

        // The keys, on F1.
        let mut help_panel = godot::classes::PanelContainer::new_alloc();
        help_panel.set_theme(&theme);
        help_panel.set_anchors_preset(godot::classes::control::LayoutPreset::CENTER);
        help_panel.set_h_grow_direction(godot::classes::control::GrowDirection::BOTH);
        help_panel.set_v_grow_direction(godot::classes::control::GrowDirection::BOTH);
        help_panel.set_visible(false);
        self.help_page = Some(self.page_in(&mut help_panel));
        hud.add_child(&help_panel);
        self.help_panel = Some(help_panel);

        // The end of an expedition: what killed the looter and what they
        // had on them.
        let mut death_panel = godot::classes::PanelContainer::new_alloc();
        death_panel.set_theme(&theme);
        death_panel.set_anchors_preset(godot::classes::control::LayoutPreset::CENTER);
        death_panel.set_h_grow_direction(godot::classes::control::GrowDirection::BOTH);
        death_panel.set_v_grow_direction(godot::classes::control::GrowDirection::BOTH);
        death_panel.set_visible(false);
        self.death_page = Some(self.page_in(&mut death_panel));
        hud.add_child(&death_panel);
        self.death_panel = Some(death_panel);

        // The end of the story: a picture of who is left, the ending's
        // words and the campaign's numbers.
        let mut ending_panel = godot::classes::PanelContainer::new_alloc();
        ending_panel.set_theme(&theme);
        ending_panel.set_anchors_preset(godot::classes::control::LayoutPreset::CENTER);
        ending_panel.set_h_grow_direction(godot::classes::control::GrowDirection::BOTH);
        ending_panel.set_v_grow_direction(godot::classes::control::GrowDirection::BOTH);
        ending_panel.set_visible(false);
        let mut column = godot::classes::VBoxContainer::new_alloc();
        column.add_theme_constant_override("separation", 12);
        let mut picture = godot::classes::HBoxContainer::new_alloc();
        picture.set_alignment(godot::classes::box_container::AlignmentMode::CENTER);
        picture.add_theme_constant_override("separation", 24);
        column.add_child(&picture);
        self.ending_page = Some(self.page_in(&mut column));
        ending_panel.add_child(&column);
        hud.add_child(&ending_panel);
        self.ending_picture = Some(picture);
        self.ending_panel = Some(ending_panel);

        // Character creation sits over everything until the looter is made.
        let mut top = CanvasLayer::new_alloc();
        top.set_layer(10);
        self.base_mut().add_child(&top);

        // A single scaled page keeps the paintings, buttons and LineEdit
        // together even in a window smaller than the design resolution.
        let mut front = godot::classes::Control::new_alloc();
        front.set_theme(&theme);
        front.set_size(crate::front::SIZE);
        front.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
        front.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        top.add_child(&front);
        self.front = Some(front.clone());
        // Applying a saved window mode can resize the viewport while Game
        // is mutably borrowed. Fit after that change has finished.
        self.base().get_viewport().unwrap().connect_flags(
            "size_changed",
            &Callable::from_object_method(&self.to_gd(), "fit_front"),
            godot::classes::object::ConnectFlags::DEFERRED,
        );
        self.fit_front();

        // The map of the country lies under the page of whoever is met there.
        let mut region = RegionUi::new_alloc();
        region.bind_mut().game = Some(self.to_gd());
        region.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        region.set_visible(false);
        front.add_child(&region);
        self.region_map = Some(region);

        let mut dialogue = DialogueUi::new_alloc();
        dialogue.bind_mut().game = Some(self.to_gd());
        dialogue.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        dialogue.set_visible(false);
        front.add_child(&dialogue);
        self.dialogue = Some(dialogue);

        let mut creation = CreationUi::new_alloc();
        creation.bind_mut().game = Some(self.to_gd());
        creation.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        front.add_child(&creation);
        creation.set_visible(false);
        self.creation = Some(creation);

        // The main menu comes first.
        let mut main_menu = MenuUi::new_alloc();
        main_menu.bind_mut().game = Some(self.to_gd());
        main_menu.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        front.add_child(&main_menu);
        self.main_menu = Some(main_menu);

        // The options, over the menu.
        let mut options = OptionsUi::new_alloc();
        options.bind_mut().game = Some(self.to_gd());
        options.set_theme(&theme);
        options.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        options.set_visible(false);
        front.add_child(&options);
        self.options = Some(options);
        self.theme = Some(theme.clone());
        self.base_db = Settings::base_volumes();
        self.settings = Settings::load();
        self.apply_settings();

        // The encyclopedia lies over everything, the opening screens
        // included, so that a skill can be looked up while choosing it.
        let mut shelf = CanvasLayer::new_alloc();
        shelf.set_layer(20);
        self.base_mut().add_child(&shelf);
        let mut codex = CodexUi::new_alloc();
        codex.set_theme(&theme);
        codex.set_visible(false);
        codex.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        shelf.add_child(&codex);
        self.codex = Some(codex);

        self.open_menu(String::new());
        if let Some(menu) = &mut self.main_menu {
            menu.bind_mut().intro();
        }
        self.refresh_ui();
    }

    fn exit_tree(&mut self) {
        // Leaving by any road saves the living.
        self.save_now();
    }

    fn process(&mut self, delta: f64) {
        self.anim_time += delta;
        self.feedback.tick(delta as f32);
        self.dog.follow(self.world.dog_at(), self.anim_time);
        self.beasts
            .follow(&self.world.beasts_seen(), self.anim_time);
        self.beasts.gallop = self.gallops();
        // The film carries its own score, including when replayed from the title.
        if self.in_menu {
            let intro = self
                .main_menu
                .as_ref()
                .is_some_and(|m| m.bind().showing_intro());
            self.audio
                .set_place(if intro { Place::Prologue } else { Place::Menu }, false);
        }
        self.audio.tick(delta as f32);
        // Talk and the journal lie over where the log is written.
        let reading = self.dialogue_open()
            || self.journaling && self.camp.as_ref().is_some_and(|c| c.is_visible());
        if self.log_rows != self.rows_for_log() {
            self.show_log();
        }
        let wide = self.wide_window();
        if let Some(log) = &mut self.log_label {
            log.set_visible(!reading && !wide);
        }
        if let Some(mut panel) = self
            .status_label
            .as_ref()
            .and_then(|l| l.get_parent_control())
        {
            panel.set_visible(!wide);
        }
        self.watch_the_making();
        self.advance_visitors(delta as f32);
        self.keep_the_looter_in_view();
        // A looter in a panic runs without being told to, eight steps a
        // second.
        let beat = |t: f64| (t * 8.0) as u64;
        if self.playing
            && !self.dialogue_open()
            && !self.context_open()
            && self.world.panicking() > 0
            && self.world.death().is_none()
            && beat(self.anim_time) != beat(self.anim_time - delta)
        {
            self.act(Action::Wait);
        }
        // Long work runs on by itself, several turns a frame, until it
        // is done, something stops it, or a key is pressed.
        if self.playing {
            for n in 0..6 {
                let walking = self.world.task().is_none() && self.world.walk().is_some();
                if self.dialogue_open()
                    || self.context_open()
                    || (self.world.task().is_none() && !walking)
                    || self.world.death().is_some()
                {
                    break;
                }
                self.act(Action::Continue);
                // A walk is watched, two steps a frame.
                if walking && n >= 1 {
                    break;
                }
            }
        }
        let mouse = self.base().get_global_mouse_position();
        self.hover = self.pointed_at(mouse).map(|p| (p.x, p.y));
        // The visible part of the map changes while the camera glides.
        if self.playing {
            self.tend_the_ground();
        }
        self.base_mut().queue_redraw();
        if let Some(layer) = &mut self.foreground {
            layer.queue_redraw();
        }
        let mini = !self.any_panel_open();
        if let Some(hud) = &mut self.hud {
            hud.bind_mut().mini = mini;
            hud.queue_redraw();
        }
        if let Some(states) = &mut self.states {
            states.queue_redraw();
        }
    }

    fn draw(&mut self) {
        let Some((x0, y0, x1, y1)) = self.cells_in_view() else {
            return;
        };
        let mut canvas = self.to_gd().upcast::<CanvasItem>();
        let level = self.world.current_level();

        let beat = (self.anim_time * 4.0) as u32;
        let camp = self.world.at_camp();
        let traces = self.world.wanderers_traces();
        if camp {
            self.art
                .camp_plots(&mut canvas, &self.world, beat, (x0, y0, x1, y1))
        }
        let village = self.world.village_ground();
        if village {
            self.art
                .village_houses(&mut canvas, &self.world, beat, (x0, y0, x1, y1));
        }
        use dungeon_core::road::Weather;
        let rain = !camp
            && self.world.weather_here() == Some(Weather::Rain)
            && !self.sky.as_ref().is_some_and(|s| s.rains());
        let here = self.world.player().pos;
        let open_country = self.world.hexagon().is_some() && here.level == 0;
        let sky = self.world.ambient_light(here.level);
        let turn = self.world.turn();
        let veil = (open_country || camp).then(|| self.veil_over((x0, y0, x1, y1), sky));
        for y in y0..y1 {
            for x in x0..x1 {
                let Some(cell) = level.cell(x, y) else {
                    continue;
                };
                let pos = GridPos::new(self.world.player().pos.level, x, y);
                // Unknown cells and solid rock stay black.
                if !self.world.is_remembered(pos) || cell.tile == dungeon_core::Tile::Void {
                    continue;
                }
                let visible = self.world.is_visible(pos);
                if village && self.world.covered(pos) {
                    continue;
                }
                if camp && self.world.covered(pos) {
                    let darkness = (6. - self.world.sight().brightness(pos).min(6) as f32) * 0.065;
                    if darkness > 0. {
                        canvas.draw_rect(
                            Rect2::new(
                                Vector2::new(x as f32, y as f32) * TILE,
                                Vector2::splat(TILE),
                            ),
                            Color::from_rgba(0.06, 0.04, 0.14, darkness),
                        );
                    }
                    continue;
                }
                let at = Vector2::new(x as f32, y as f32) * TILE;
                let hovered = self.hover == Some((x, y));
                // The ground itself is already there, drawn by its chunk.
                // What shuts a mound is in the picture of its mouth.
                if visible {
                    crate::magic::spell_tile(
                        &mut canvas,
                        &self.world,
                        pos,
                        at,
                        self.anim_time as f32,
                    );
                }
                if open_country {
                    self.landmark_ground(&mut canvas, pos);
                    if visible {
                        self.art.print(&mut canvas, &self.world, pos);
                    }
                }
                let drawn =
                    self.ground_look(pos, cell).mound.is_some() && self.art.has_mound_mouth();
                for s in &cell.structures {
                    let st = self.world.structure(*s);
                    // A concealed recess is plain wall until it is found.
                    // Nobody stands where one of the camp has walked off.
                    if st.hidden
                        || (st.gone
                            && matches!(
                                st.kind,
                                StructureKind::CampFolk(_)
                                    | StructureKind::Dweller(_)
                                    | StructureKind::Sought(_)
                                    | StructureKind::Home(_)
                            ))
                        || (st.kind == StructureKind::Remains && self.feedback.falling_at(pos))
                    {
                        continue;
                    }
                    let laden = st
                        .container
                        .is_some_and(|c| !self.world.container(c).is_empty())
                        || st.burial.is_some();
                    if camp
                        && self.world.camp_tile(pos) == Some('x')
                        && st.state == OpenState::Closed
                    {
                        self.art
                            .blit_sheet(&mut canvas, "camp/fittings", 2, at, false);
                        continue;
                    }
                    if (camp || village)
                        && matches!(
                            st.kind,
                            StructureKind::Building(_)
                                | StructureKind::BuildingPart
                                | StructureKind::CampFolk(dungeon_core::Trader::Diggers)
                        )
                    {
                        continue;
                    }
                    let at = if st.kind == StructureKind::CampFolk(dungeon_core::Trader::Keeper) {
                        at - Vector2::new(0., TILE * 0.68)
                    } else {
                        at
                    };
                    if let StructureKind::OldHand(n) = st.kind {
                        let look = self
                            .world
                            .old_hand(n)
                            .map(|r| figure::named(&self.world, &r.name, r.background));
                        if !self.art.old_hand(&mut canvas, at, look.as_deref()) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    // The last of the blood is not any heap of bones.
                    if st.kind == StructureKind::Remains
                        && self.world.where_she_fell() == Some(pos)
                        && self.art.her_body(&mut canvas, at)
                    {
                        continue;
                    }
                    if let StructureKind::Fallen(who) = st.kind {
                        if !self.art.fallen(&mut canvas, who, hovered, at) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let StructureKind::Landmark(_) = st.kind {
                        if !self.landmark_piece(&mut canvas, pos, hovered, beat) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let StructureKind::Sought(who) = st.kind {
                        if !self.art.sought(&mut canvas, who, hovered, at) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let StructureKind::Spot(spot) = st.kind {
                        if !self.art.spot(&mut canvas, spot, hovered, at) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let StructureKind::Home(part) = st.kind {
                        if !self.home_piece(&mut canvas, part, pos, hovered, beat) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let StructureKind::Raised(what) = st.kind {
                        let live = match what {
                            dungeon_core::bushcraft::Raised::Fire => self.world.fire_burns(*s),
                            dungeon_core::bushcraft::Raised::Withy => self.world.fish_in(*s) == 0,
                            _ => st.state == OpenState::Open,
                        };
                        if !self.art.raised(&mut canvas, what, live, hovered, beat, at) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let StructureKind::Carcass(what) = st.kind {
                        let left = (pos.x + pos.y) % 2 == 0;
                        if !self.art.carcass(&mut canvas, what, hovered, at, left) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let StructureKind::Dweller(who) = st.kind {
                        // Each of them on a beat of their own.
                        let own = beat / 2 + pos.x as u32 * 3 + pos.y as u32;
                        if !self.art.dweller(&mut canvas, who, own, hovered, at) {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    if let Some(done) =
                        self.art
                            .camp_thing(&mut canvas, st.kind, beat, at, &self.world)
                    {
                        if !done {
                            paint::structure(&mut canvas, st, at);
                        }
                        continue;
                    }
                    // A part of a puzzle has a picture for the state it
                    // is in, and a statue a mark for the way it looks.
                    if let Some((sheet, pair)) = self.world.puzzle_sheet(*s) {
                        if !self.art.sheet_pair(&mut canvas, sheet, pair, hovered, at) {
                            paint::structure(&mut canvas, st, at);
                        }
                        if let Some(way) = self.world.statue_way(*s) {
                            paint::gaze(&mut canvas, way, at);
                        }
                        continue;
                    }
                    // Offset the loose stone to expose a strip of its socket.
                    // After it comes out, only the hollow remains.
                    let face = if self.world.is_wall_stone(*s) {
                        let socket = at + Vector2::new(-2., 2.);
                        if st.state == OpenState::Closed {
                            self.art.sheet_pair(
                                &mut canvas,
                                "structures/flagstone",
                                1,
                                false,
                                socket,
                            );
                            at + Vector2::new(2., 4.)
                        } else {
                            socket
                        }
                    } else {
                        at
                    };
                    // What shuts a mound is already in the picture of it.
                    // A keepers' stone is set in the mouth, over its picture.
                    let over = drawn && st.kind != StructureKind::KeepersSeal;
                    if !over
                        && !crate::graves::draw(
                            &self.art,
                            &self.world,
                            &mut canvas,
                            *s,
                            hovered,
                            at,
                        )
                        && !crate::crypt::furnishing(
                            &self.art,
                            &self.world,
                            &mut canvas,
                            st,
                            hovered,
                            at,
                        )
                        && !self.art.structure(&mut canvas, st, laden, hovered, face)
                    {
                        paint::structure(&mut canvas, st, at);
                    }
                    if st.kind == StructureKind::ShaftFoot && self.world.rope_at(*s) {
                        self.art.rope_from_above(&mut canvas, hovered, at);
                    }
                    // Grave mold is always plain to see on its goods.
                    if visible && self.world.mold_at(st.pos) && !self.art.mold(&mut canvas, at) {
                        paint::mold(&mut canvas, at);
                    }
                    // Work begun and not finished shows how far it has got.
                    if let Some(done) = st.progress().filter(|_| visible) {
                        let bar = Rect2::new(
                            at + Vector2::new(3.0, TILE - 5.0),
                            Vector2::new(TILE - 6.0, 3.0),
                        );
                        canvas.draw_rect(bar, Color::from_rgba8(20, 18, 16, 230));
                        canvas.draw_rect(
                            Rect2::new(bar.position, Vector2::new(bar.size.x * done, 3.0)),
                            Color::from_rgba8(226, 190, 96, 255),
                        );
                    }
                }
                for (_, what) in traces.iter().filter(|(p, _)| *p == pos && visible) {
                    self.art.trace(&mut canvas, *what, beat, at);
                }
                if pos.level == 0 && self.world.unmarked_at(pos) {
                    crate::engines::turf(&self.art, &mut canvas, at);
                }
                // Traps the looter knows of, and gas hanging in the air.
                for t in self.world.found_traps_at(pos) {
                    let trap = &self.world.traps()[t];
                    if trap.disarmed && !trap.kind.is_pit() {
                        continue;
                    }
                    let (art, time) = (&self.art, self.anim_time);
                    if crate::engines::trap(art, &self.world, &mut canvas, t, at, time) {
                        continue;
                    }
                    if !self.art.trap(&mut canvas, trap, hovered, at) {
                        canvas
                            .draw_rect_ex(
                                Rect2::new(at + Vector2::splat(4.0), Vector2::splat(TILE - 8.0)),
                                Color::from_rgba8(200, 60, 50, 255),
                            )
                            .filled(false)
                            .width(2.0)
                            .done();
                    }
                }
                let gassed = visible
                    && self
                        .world
                        .clouds()
                        .iter()
                        .any(|c| c.pos.level == pos.level && c.pos.distance(pos) <= 1);
                if gassed {
                    canvas.draw_rect(
                        Rect2::new(at, Vector2::splat(TILE)),
                        Color::from_rgba8(150, 170, 90, 90),
                    );
                }
                // Like the original, show at most the three topmost items.
                // Loose things are only shown while in view.
                let shown = if visible { cell.items.len().min(3) } else { 0 };
                for (n, i) in cell.items[cell.items.len() - shown..].iter().enumerate() {
                    if self.feedback.airborne(*i) {
                        continue;
                    }
                    let at = at + Vector2::new((n + 3 - shown) as f32 * 5.0 - 10.0, 0.0);
                    let item = self.world.item(*i);
                    if !self.art.ground_item(&mut canvas, item, hovered, at) {
                        paint::item(&mut canvas, item.kind, at, Vector2::splat(TILE));
                    }
                }
                // Keep the memory veil and unlit cells independent of the
                // shader. Lit sprites already carry their own falloff.
                let brightness = self.world.sight().brightness(pos);
                let shade = if let Some(veil) = &veil {
                    paint::veil(&mut canvas, at, veil.corners(x, y));
                    Color::TRANSPARENT_BLACK
                } else if !visible {
                    Color::from_rgba(0.03, 0.03, 0.07, 0.7)
                } else if self.lighting.is_some() && brightness > sky {
                    Color::TRANSPARENT_BLACK
                } else {
                    let mut b = brightness.min(6) as f32;
                    if camp && self.world.camp_plot(pos).is_some() {
                        b = b.max(4.)
                    }
                    Color::from_rgba(0.02, 0.01, 0.0, (6.0 - b) * 0.09)
                };
                if shade.a > 0.0 {
                    canvas.draw_rect(Rect2::new(at, Vector2::splat(TILE)), shade);
                }
                if rain && visible && self.world.camp_plot(pos).is_none() {
                    // A few slanting streaks a cell, falling with the turns.
                    let seed = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)) as u32;
                    for n in 0..3u32 {
                        let h = seed
                            .wrapping_add((turn as u32).wrapping_mul(2_654_435_761))
                            .wrapping_add(n * 40_503);
                        let h = h ^ (h >> 13);
                        let dx = (h % 56) as f32 + 4.0;
                        let dy = ((h >> 8) % 44) as f32 + 4.0;
                        let from = at + Vector2::new(dx, dy);
                        canvas
                            .draw_line_ex(
                                from,
                                from + Vector2::new(-4.0, 14.0),
                                Color::from_rgba(0.72, 0.78, 0.86, 0.35),
                            )
                            .width(1.0)
                            .done();
                    }
                }
            }
        }

        if open_country || camp {
            self.draw_crowns(&mut canvas, (x0, y0, x1, y1));
        }
        if open_country {
            self.landmark_crowns(&mut canvas);
            self.home_house(&mut canvas, beat);
            self.airs.draw(
                &mut canvas,
                &self.art,
                &self.world,
                self.anim_time,
                (x0, y0, x1, y1),
            );
        }
        // Out on the moor, and under a mound after one of them.
        if camp || here.level == 0 || self.world.is_crypt_level(here.level) {
            self.art
                .walkers(&mut canvas, &self.world, beat, (x0, y0, x1, y1));
        }
        if village {
            let view = (x0, y0, x1, y1);
            self.art.village_folk(&mut canvas, &self.world, beat, view);
            self.art.village_glow(&mut canvas, &self.world, beat, view);
        }
        if camp {
            self.art
                .camp_life(&mut canvas, &self.world, beat, (x0, y0, x1, y1));
            self.art
                .camp_glow(&mut canvas, &self.world, beat, (x0, y0, x1, y1))
        }
        if camp {
            for (p, _) in self.world.pavilion_guards() {
                if self.world.is_visible(p) && !self.world.covered(p) {
                    let at = Vector2::new(p.x as f32, p.y as f32) * TILE;
                    self.art.blit_sheet(
                        &mut canvas,
                        "creatures/man_at_arms",
                        (beat / 2) % 2,
                        at,
                        p.x > self.world.player().pos.x,
                    );
                }
            }
            if let Some((at, frame, left)) = self.guard.pose(TILE) {
                self.art
                    .blit_sheet(&mut canvas, "creatures/man_at_arms", frame, at, left);
            }
        }
        let guide = if self.world.guide_waiting() {
            if let Some((at, frame, left)) = self.approach.pose(TILE) {
                self.art
                    .blit_sheet(&mut canvas, "creatures/radnar", frame, at, left);
            }
            None
        } else {
            self.world
                .guide_position()
                .or_else(|| self.world.radnar_at_alehouse())
        };
        let riders = self.world.riders_in_camp();
        for (pos, sheet) in [
            (guide, "creatures/radnar"),
            (self.world.fighter_position(), "creatures/varashi"),
            (self.world.vergevil_position(), "creatures/vergevil"),
            (self.world.lighter_position(), "creatures/hollow_boy"),
            (self.world.chamberlain_position(), "creatures/chamberlain"),
            (self.world.odrun_position(), "creatures/odrun"),
            (riders.first().copied(), "creatures/kings_rider"),
            (riders.get(1).copied(), "creatures/kings_rider"),
        ] {
            if let Some(p) = pos.filter(|p| self.world.is_visible(*p)) {
                let at = Vector2::new(p.x as f32, p.y as f32) * TILE;
                self.art.blit_sheet(
                    &mut canvas,
                    sheet,
                    (beat / 2) % 2,
                    at,
                    p.x > self.world.player().pos.x,
                );
            }
        }

        // What the looter has laid on the floor or set burning.
        let level = self.world.player().pos.level;
        let on_screen = |p: GridPos| {
            p.level == level
                && p.x >= x0
                && p.x < x1
                && p.y >= y0
                && p.y < y1
                && !self.world.covered(p)
        };
        for salt in self.world.salt_lines() {
            if !on_screen(salt.pos) || !self.world.is_remembered(salt.pos) {
                continue;
            }
            let at = Vector2::new(salt.pos.x as f32, salt.pos.y as f32) * TILE;
            let grey = Color::from_rgba(0.86, 0.9, 0.92, 0.9);
            for n in 0..9 {
                let x = 3.0 + n as f32 * 3.2;
                let y = 15.0 + ((n * 7) % 3) as f32;
                canvas.draw_rect(
                    Rect2::new(at + Vector2::new(x, y), Vector2::new(2.0, 2.0)),
                    grey,
                );
            }
        }
        for line in self.world.alarm_lines() {
            if !on_screen(*line) || !self.world.is_remembered(*line) {
                continue;
            }
            let at = Vector2::new(line.x as f32, line.y as f32) * TILE;
            canvas
                .draw_line_ex(
                    at + Vector2::new(1.0, 22.0),
                    at + Vector2::new(TILE - 1.0, 22.0),
                    Color::from_rgba(0.78, 0.7, 0.5, 0.9),
                )
                .width(1.0)
                .done();
            canvas.draw_rect(
                Rect2::new(at + Vector2::new(14.0, 22.0), Vector2::new(3.0, 4.0)),
                Color::from_rgba(0.85, 0.7, 0.3, 1.0),
            );
        }
        let flicker = (self.anim_time * 9.0) as i32;
        for (patches, fire) in [(self.world.fires(), true), (self.world.smokes(), false)] {
            for patch in patches {
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let p = GridPos::new(patch.pos.level, patch.pos.x + dx, patch.pos.y + dy);
                        if !on_screen(p) || !self.world.is_visible(p) || self.world.blocks_way(p) {
                            continue;
                        }
                        let at = Vector2::new(p.x as f32, p.y as f32) * TILE;
                        if fire {
                            canvas.draw_rect(
                                Rect2::new(at, Vector2::splat(TILE)),
                                Color::from_rgba(0.9, 0.35, 0.08, 0.3),
                            );
                            for n in 0..4 {
                                let seed = p.x * 31 + p.y * 17 + n * 7 + flicker;
                                let x = 3.0 + (n * 7) as f32;
                                let h = 8.0 + (seed.rem_euclid(9)) as f32;
                                canvas.draw_rect(
                                    Rect2::new(
                                        at + Vector2::new(x, TILE - 4.0 - h),
                                        Vector2::new(5.0, h),
                                    ),
                                    Color::from_rgba(0.98, 0.62, 0.15, 0.85),
                                );
                                canvas.draw_rect(
                                    Rect2::new(
                                        at + Vector2::new(x + 1.0, TILE - 4.0 - h * 0.55),
                                        Vector2::new(3.0, h * 0.55),
                                    ),
                                    Color::from_rgba(1.0, 0.92, 0.55, 0.9),
                                );
                            }
                        } else {
                            canvas.draw_rect(
                                Rect2::new(at, Vector2::splat(TILE)),
                                Color::from_rgba(0.5, 0.55, 0.5, 0.55),
                            );
                            for n in 0..3 {
                                let seed = p.x * 13 + p.y * 29 + n * 11;
                                let x = 6.0 + (seed.rem_euclid(20)) as f32;
                                let y = 6.0 + ((seed / 3).rem_euclid(20)) as f32;
                                canvas.draw_circle(
                                    at + Vector2::new(x, y),
                                    6.0 + ((seed + flicker / 3).rem_euclid(3)) as f32,
                                    Color::from_rgba(0.66, 0.7, 0.64, 0.5),
                                );
                            }
                        }
                    }
                }
            }
        }

        crate::magic::circles(&mut canvas, &self.world, self.anim_time as f32);
        // A warded threshold: a line of ash across it, faintly alight.
        for ward in self.world.wards() {
            let (x, y) = (ward.pos.x, ward.pos.y);
            if ward.pos.level != self.world.player().pos.level
                || x < x0
                || x >= x1
                || y < y0
                || y >= y1
                || !self.world.is_remembered(ward.pos)
            {
                continue;
            }
            let at = Vector2::new(x as f32, y as f32) * TILE;
            let ash = Color::from_rgba(0.72, 0.74, 0.8, 0.85);
            let glow = Color::from_rgba(0.55, 0.75, 0.95, 0.35);
            for (ax, ay, bx, by) in [(3.0, 15.0, 29.0, 17.0), (3.0, 17.0, 29.0, 15.0)] {
                canvas
                    .draw_line_ex(at + Vector2::new(ax, ay), at + Vector2::new(bx, by), ash)
                    .width(1.5)
                    .done();
            }
            canvas
                .draw_rect_ex(
                    Rect2::new(at + Vector2::new(2.0, 12.0), Vector2::new(TILE - 4.0, 8.0)),
                    glow,
                )
                .filled(false)
                .width(1.0)
                .done();
        }

        // Chalk on the stone shows wherever it has been seen.
        let level_now = self.world.player().pos.level;
        for mark in self.world.marks() {
            let (x, y) = (mark.pos.x, mark.pos.y);
            if !mark.chalk
                || mark.pos.level != level_now
                || x < x0
                || x >= x1
                || y < y0
                || y >= y1
                || !self.world.is_remembered(mark.pos)
            {
                continue;
            }
            let at = Vector2::new(x as f32, y as f32) * TILE;
            let white = Color::from_rgba(0.95, 0.95, 0.9, 0.9);
            // An arrow scrawled low on the stone.
            let (a, b) = (
                at + Vector2::new(7.0, TILE - 7.0),
                at + Vector2::new(17.0, TILE - 15.0),
            );
            canvas.draw_line_ex(a, b, white).width(1.5).done();
            canvas
                .draw_line_ex(b, b + Vector2::new(-5.0, 0.5), white)
                .width(1.5)
                .done();
            canvas
                .draw_line_ex(b, b + Vector2::new(-0.5, 5.0), white)
                .width(1.5)
                .done();
        }

        // What follows: a pale shape at the edge of the light that is
        // never quite still and never quite there.
        if let Some(mut ghost) = self.world.apparition() {
            if self
                .dialogue
                .as_ref()
                .is_some_and(|d| d.is_visible() && d.bind().speaking_to_ghost())
            {
                ghost.pose = 1;
                ghost.opacity = dungeon_core::voices::Apparition::SPEAKING;
            }
            let pos = ghost.pos;
            if pos.x >= x0 && pos.x < x1 && pos.y >= y0 && pos.y < y1 {
                let at = Vector2::new(pos.x as f32, pos.y as f32) * TILE;
                let alpha = ghost.opacity
                    + if self.settings.contrast {
                        0.24
                    } else {
                        0.015 * (self.anim_time * 0.87).sin() as f32
                    };
                if !self.art.ghost(
                    &mut canvas,
                    ghost,
                    at,
                    alpha,
                    pos.x > self.world.player().pos.x,
                ) {
                    paint::ghost(&mut canvas, at, alpha);
                }
            }
        }

        self.draw_beasts(&mut canvas, open_country);
        self.draw_dog(&mut canvas, open_country);
        // The Wyrm first: it is larger than its tile, and whoever stands
        // by it stays in view.
        let huge = |id: ActorId| self.world.actor(id).kind == ActorKind::LichDragon;
        let wyrms = self.world.actors().filter(|(id, _)| huge(*id));
        let rest = self.world.actors().filter(|(id, _)| !huge(*id));
        for (id, actor) in wyrms.chain(rest) {
            if id == ActorId::PLAYER {
                continue;
            }
            let frame = (self.anim_time * 4.0) as u32 + id.0;
            let state = actor.mind.state;
            let Some(figure) = self.figure(id) else {
                continue;
            };
            if !self.world.is_visible(figure.tile) {
                continue;
            }
            let (x, y) = (figure.tile.x, figure.tile.y);
            // Its wings and head come into the view before its tile does.
            let over = if huge(id) { WYRM_TILES } else { 0 };
            if x < x0 - over || x >= x1 + over || y < y0 || y >= y1 + over {
                continue;
            }
            let tile = Vector2::new(x as f32, y as f32) * TILE;
            let at = tile + figure.offset;
            let right = figure.right;
            if !self.creature_sprite(&mut canvas, id, &figure, at) {
                let lying = state == State::Dormant && actor.kind != ActorKind::StoneWarden;
                match actor.kind {
                    ActorKind::RatPack => paint::rat_pack(&mut canvas, at, right, frame),
                    ActorKind::BoneWalker => {
                        paint::bone_walker(&mut canvas, at, right, frame, lying)
                    }
                    ActorKind::Looter | ActorKind::RivalLooter | ActorKind::GangLeader => {
                        paint::player(&mut canvas, at, right)
                    }
                    _ => paint::shambler(&mut canvas, at, right, frame),
                }
            }
            if open_country {
                self.draw_leaves_over(&mut canvas, figure.tile, at);
            }
        }
        let player = self.figure(ActorId::PLAYER).unwrap();
        let p = player.tile;
        let at = Vector2::new(p.x as f32, p.y as f32) * TILE + player.offset;
        if !self.world.mistform() {
            if self.mount().is_some() {
                self.draw_rider(&mut canvas, at, player.right, player.pose);
            } else {
                self.draw_looter(canvas.clone(), at, player.right, player.pose, beat);
            }
        }
        if open_country {
            self.draw_leaves_over(&mut canvas, p, at);
        }
        crate::magic::spell_caster(&mut canvas, &self.world, at, self.anim_time as f32);
        if self.world.shrouded() {
            crate::magic::veil(
                &mut canvas,
                at + Vector2::splat(TILE * 0.5),
                self.anim_time as f32,
            );
        }
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        self.handle_input(event);
    }
}

#[godot_api]
impl Game {
    #[func]
    fn draw_foreground(&self) {
        let Some((x0, y0, x1, y1)) = self.cells_in_view() else {
            return;
        };
        let Some(layer) = self.foreground.clone() else {
            return;
        };
        let mut canvas = layer.upcast::<CanvasItem>();
        self.draw_aim(&mut canvas);
        if let Some((x, y)) = self.hover.filter(|_| self.aim.is_none()) {
            let rect = Rect2::new(
                Vector2::new(x as f32, y as f32) * TILE,
                Vector2::splat(TILE),
            );
            canvas
                .draw_rect_ex(rect, Color::from_rgba8(255, 230, 120, 110))
                .filled(false)
                .width(1.0)
                .done();
        }

        // Only discoveries in sight get a mark above the stonework.
        for p in self.world.noticed_walls() {
            if p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1 {
                crate::crypt::mark_find(&mut canvas, Vector2::new(p.x as f32, p.y as f32) * TILE);
            }
        }

        let coming = self.world.coming();
        crate::engines::moving(&self.art, &self.world, &mut canvas, self.anim_time);
        crate::melee_ui::ground(&mut canvas, &self.world, &coming, self.anim_time);
        let words = self.theme.as_ref().and_then(|t| t.get_default_font());

        // Animate a figure and its marks from the same pose, including
        // strikes playing back after the actor has already moved.
        for (id, actor) in self.world.actors() {
            if id == ActorId::PLAYER {
                continue;
            }
            let Some(figure) = self.figure(id) else {
                continue;
            };
            if !self.world.is_visible(figure.tile) {
                // Red sight shows blood and thread through the stone.
                let (x, y) = (actor.pos.x, actor.pos.y);
                let near = x >= x0 && x < x1 && y >= y0 && y < y1;
                // Bat ears hear where it stands: rings going out from it.
                if near && self.world.heard_through(id) {
                    let at = Vector2::new(x as f32 + 0.5, y as f32 + 0.5) * TILE;
                    for ring in 0..2 {
                        let out = (self.anim_time as f32 * 0.8 + ring as f32 * 0.5).fract();
                        let pale = Color::from_rgba(0.78, 0.86, 0.95, 0.7 * (1.0 - out));
                        canvas
                            .draw_arc_ex(
                                at,
                                TILE * (0.1 + 0.35 * out),
                                0.0,
                                std::f32::consts::TAU,
                                20,
                                pale,
                            )
                            .width(1.5)
                            .done();
                    }
                }
                if near && self.world.red_sighted(id) {
                    let beat = 0.45 + 0.2 * (self.anim_time * 3.0).sin() as f32;
                    let at = Vector2::new(x as f32 + 0.5, y as f32 + 0.5) * TILE;
                    canvas.draw_circle(at, TILE * 0.3, Color::from_rgba(0.75, 0.08, 0.06, beat));
                }
                continue;
            }
            let (x, y) = (figure.tile.x, figure.tile.y);
            if x < x0 || x >= x1 || y < y0 || y >= y1 {
                continue;
            }
            let tile = Vector2::new(x as f32, y as f32) * TILE;
            let at = tile + figure.offset;
            if figure.pose == Pose::Fallen && !actor.alive {
                continue;
            }
            crate::magic::ally_mark(&mut canvas, &self.world, id, at);
            // What it is about to do, over what it is about.
            let busy = crate::melee_ui::over(
                &mut canvas,
                words.as_ref(),
                &self.world,
                &coming,
                id,
                at,
                self.anim_time,
            );
            // What it is about: after the looter, or looking for them.
            let mark = match actor.mind.state {
                _ if busy => None,
                State::Hunting => Some(("!", Color::from_rgba8(235, 80, 60, 255))),
                State::Investigating => Some(("?", Color::from_rgba8(240, 210, 90, 255))),
                // They always run, and their legs say so.
                State::Fleeing if actor.kind.is_shy() => None,
                State::Fleeing => Some(("~", Color::from_rgba8(150, 200, 235, 255))),
                _ => None,
            };
            if let (Some((text, colour)), Some(font)) = (
                mark,
                godot::classes::ThemeDb::singleton().get_fallback_font(),
            ) {
                let bob = ((self.anim_time * 5.0).sin() * 1.5) as f32;
                canvas
                    .draw_string_ex(&font, at + Vector2::new(13.0, 4.0 + bob), text)
                    .font_size(10)
                    .modulate(colour)
                    .done();
            }
            // What it has taken, as notches out of a bar.
            if let Some(stats) = actor.kind.stats().filter(|_| figure.hits > 0) {
                let total = stats.hits + actor.extra_hits + self.world.out_of_tier(id) as u32;
                let left = total.saturating_sub(figure.hits) as f32 / total as f32;
                let bar = Rect2::new(at + Vector2::new(4.0, 1.0), Vector2::new(TILE - 8.0, 2.0));
                canvas.draw_rect(bar, Color::from_rgba8(40, 10, 10, 220));
                canvas.draw_rect(
                    Rect2::new(bar.position, Vector2::new(bar.size.x * left, 2.0)),
                    Color::from_rgba8(200, 60, 50, 255),
                );
            }
            if self.target == Some(id) {
                canvas
                    .draw_rect_ex(
                        Rect2::new(tile, Vector2::splat(TILE)),
                        Color::from_rgba8(220, 70, 60, 200),
                    )
                    .filled(false)
                    .width(1.0)
                    .done();
            }
        }
        if let Some(font) = self
            .theme
            .as_ref()
            .and_then(|theme| theme.get_default_font())
        {
            self.feedback
                .draw(&mut canvas, &font, &self.world, &self.art);
        }
    }

    fn handle_input(&mut self, event: Gd<InputEvent>) {
        if self.making.is_some() {
            // Nothing to do on the trail but walk it.
            return;
        }
        // F2 opens the encyclopedia from anywhere; while it is open it
        // takes every key itself.
        if self.codex_open() {
            return;
        }
        if let Ok(key) = event.clone().try_cast::<InputEventKey>() {
            if key.is_pressed() && !key.is_echo() && key.get_keycode() == Key::F2 {
                self.open_codex();
                return;
            }
        }
        if self.options_open() {
            self.options_input(event);
            return;
        }
        if self.in_menu {
            self.menu_input(event);
            return;
        }
        if !self.playing {
            self.creation_input(event);
            return;
        }
        if self.world.death().is_some() {
            // The dead only begin again.
            if let Ok(key) = event.try_cast::<InputEventKey>() {
                if key.is_pressed()
                    && !key.is_echo()
                    && matches!(key.get_keycode(), Key::ENTER | Key::KP_ENTER)
                {
                    self.begin_again();
                }
            }
            return;
        }
        if self.ending_open() {
            // The ending stays until Enter; then the game goes on.
            if let Ok(key) = event.try_cast::<InputEventKey>() {
                if key.is_pressed()
                    && !key.is_echo()
                    && matches!(key.get_keycode(), Key::ENTER | Key::KP_ENTER | Key::ESCAPE)
                {
                    self.close_ending();
                }
            }
            return;
        }
        if self.context_open() {
            if let Ok(key) = event.try_cast::<InputEventKey>() {
                if let Some(menu) = self.context.as_mut().filter(|_| key.is_pressed()) {
                    menu.bind_mut().key(key.get_keycode());
                }
            }
            return;
        }
        if self.dialogue_open() {
            if let Ok(key) = event.try_cast::<InputEventKey>() {
                if key.is_pressed() {
                    self.dialogue_key(key.get_keycode(), key.is_echo());
                }
            }
            return;
        }
        if self.states_open() {
            // The list reads the keys by what they do, so that the key
            // that opened it shuts it wherever it is bound.
            if let Ok(key) = event.clone().try_cast::<InputEventKey>() {
                if key.is_pressed() {
                    let key = key.get_keycode();
                    let key = self.settings.translate(key).unwrap_or(key);
                    if let Some(states) = &mut self.states {
                        states.bind_mut().list_key(key);
                    }
                }
            } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
                if button.is_pressed() {
                    self.click_states(button.get_button_index(), button.get_position());
                }
            }
            return;
        }
        if let Ok(key) = event.clone().try_cast::<InputEventKey>() {
            if key.is_pressed() && self.region_open() {
                self.region_key(key.get_keycode(), key.is_echo());
            } else if key.is_pressed() && (self.map_open() || self.chalking.is_some()) {
                self.map_key(
                    key.get_keycode(),
                    key.get_unicode(),
                    key.is_echo(),
                    key.is_shift_pressed(),
                );
            } else if key.is_pressed() && self.trading().is_some() {
                self.trade_key(key.get_keycode(), key.is_echo());
            } else if key.is_pressed() && (self.dealing().is_some() || self.parleying()) {
                self.camp_key(key.get_keycode(), key.is_echo());
            } else if key.is_pressed() {
                if let Some(code) = self.play_key(key.get_keycode()) {
                    self.on_key(code, key.is_echo(), key.is_shift_pressed());
                }
            }
        } else if self.aim.is_some() && event.is_class("InputEventMouseMotion") {
            let at = self.base().get_global_mouse_position();
            let x = (at.x / TILE).floor() as i32;
            let y = (at.y / TILE).floor() as i32;
            if let Some((_, cursor, _)) = &mut self.aim {
                if self.world.current_level().cell(x, y).is_some() {
                    *cursor = GridPos::new(cursor.level, x, y);
                }
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if button.is_pressed()
                && !self.click_states(button.get_button_index(), button.get_position())
            {
                self.on_click(button.get_button_index(), button.get_position());
            }
        }
    }

    pub(crate) fn states_open(&self) -> bool {
        self.states.as_ref().is_some_and(|s| s.bind().is_open())
    }

    /// A click that landed on the pack while the list lay over it.
    #[func]
    fn states_click(&mut self, button: i32, point: Vector2) {
        self.click_states(MouseButton::from_ord(button), point);
    }

    /// Gives a click to the icons first. The map, a trader's list and an
    /// aimed throw keep theirs.
    fn click_states(&mut self, button: MouseButton, point: Vector2) -> bool {
        if self.map_open()
            || self.region_open()
            || self.aim.is_some()
            || self.choosing_dig
            || self.camp.as_ref().is_some_and(|c| c.is_visible())
            || self.trade.as_ref().is_some_and(|t| t.is_visible())
        {
            return false;
        }
        self.states
            .as_mut()
            .is_some_and(|s| s.bind_mut().click(button, point))
    }

    /// The looter has been told to run.
    pub(crate) fn runs(&self) -> bool {
        self.running
    }

    /// An aimed action or a shovel takes the next click on the ground.
    pub(crate) fn choosing_tile(&self) -> bool {
        self.aim.is_some() || self.choosing_dig
    }

    /// How the looter goes about, for the icons.
    pub(crate) fn stride(&self) -> dungeon_core::status::Stride {
        use dungeon_core::status::Stride;
        if self.sneaking {
            Stride::Sneak
        } else if self.running && self.world.runs().is_ok() {
            Stride::Run
        } else {
            Stride::Walk
        }
    }

    /// Where the character sheet begins, while it is shown.
    pub(crate) fn sheet_left(&self) -> Option<f32> {
        self.sheet_panel
            .as_ref()
            .filter(|s| s.is_visible())
            .map(|s| s.get_global_rect().position.x)
    }

    /// The icons under the bars, for the test scripts: "body weak", "body
    /// strong", "magic", "mood N" and "clean" change the looter, "show
    /// ID" holds the card of one of them open and "hide" lets it go.
    /// Reads "shown IDS list BOOL page N of N".
    #[func]
    fn status_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        let Some(mut states) = self.states.clone() else {
            return GString::new();
        };
        if let Some(id) = what.strip_prefix("show ") {
            let status = dungeon_core::status::Status::ALL
                .iter()
                .find(|s| s.id() == id);
            states.bind_mut().pinned = status.copied();
        } else if what == "hide" {
            states.bind_mut().pinned = None;
        } else if !what.is_empty() && !self.world.qa_statuses(&what) {
            return GString::from("refused");
        }
        self.refresh_ui();
        let line = states.bind().line();
        GString::from(line.as_str())
    }

    /// The middle of an icon on the screen, for the test scripts; far
    /// away when it is not shown.
    #[func]
    fn status_icon(&self, id: GString) -> Vector2 {
        let id = id.to_string();
        dungeon_core::status::Status::ALL
            .iter()
            .find(|s| s.id() == id)
            .and_then(|s| self.states.as_ref()?.bind().cell_of(*s))
            .unwrap_or(Vector2::new(-1000.0, -1000.0))
    }

    /// Whether a new looter's field is still being made: the test
    /// scripts wait on this before they press anything more.
    #[func]
    fn is_making(&self) -> bool {
        self.making.is_some()
    }

    #[func]
    fn fit_front(&mut self) {
        let size = self.base().get_viewport_rect().size;
        let ratios = size / crate::front::SIZE;
        let scale = ratios.x.min(ratios.y).max(0.01);
        if let Some(front) = &mut self.front {
            front.set_scale(Vector2::splat(scale));
            front.set_position(((size - crate::front::SIZE * scale) * 0.5).round());
        }
        if let Some(menu) = &mut self.main_menu {
            menu.queue_redraw();
        }
        if let Some(creation) = &mut self.creation {
            creation.queue_redraw();
        }
        self.set_zoom(self.zoom_wish);
    }

    /// The scripted drivers start at the title, even on a fresh save.
    #[func]
    fn skip_intro(&mut self) {
        if let Some(menu) = &mut self.main_menu {
            menu.bind_mut().skip_intro();
        }
    }

    /// Start a fresh probe without touching the player's save or key file.
    #[func]
    fn qa_combat_start(&mut self, case: GString, seed: i64) -> bool {
        let Some(world) = crate::qa::combat_arena(&case.to_string(), seed as u64) else {
            return false;
        };
        self.start_probe(world, "user://combat-probe/save");
        true
    }

    #[func]
    fn qa_magic_start(&mut self, case: GString, seed: i64) -> bool {
        let Some(world) = crate::qa::magic_arena(&case.to_string(), seed as u64) else {
            return false;
        };
        self.start_probe(world, "user://magic-probe/save");
        self.qa_old_rites = !matches!(case.to_string().as_str(), "schools" | "rituals");
        true
    }

    /// For the scripted casts recorded before the school rites.
    #[func]
    fn qa_legacy_rites(&mut self, on: bool) {
        self.qa_old_rites = on;
    }

    #[func]
    fn qa_ritual_state(&self) -> GString {
        let asking = self
            .camp
            .as_ref()
            .is_some_and(|c| c.bind().confirming_rite());
        let preparing = self
            .world
            .task()
            .is_some_and(|t| matches!(t.job, Job::Ritual { .. }));
        GString::from(
            format!(
                "kit {} confirm {asking} preparing {preparing} eternal {} turn {}",
                self.ritual_kit,
                self.world.has_eternal_flame(),
                self.world.turn()
            )
            .as_str(),
        )
    }

    #[func]
    fn switch_ritual_kit(&mut self) {
        if self.riting && !self.qa_old_rites {
            self.ritual_kit = !self.ritual_kit;
            self.refresh_rites();
        }
    }

    fn start_probe(&mut self, world: World, save_dir: &str) {
        self.skip_intro();
        self.save_dir = godot::classes::ProjectSettings::singleton()
            .globalize_path(save_dir)
            .to_string()
            .into();
        self.settings.keys = Settings::default().keys;
        self.world = world;
        self.probe_trace = Some(Vec::new());
        self.anim_time = 0.0;
        self.clear_the_ground();
        self.enter_play();
        self.set_zoom(4.0);
        self.show_log();
        self.refresh_ui();
    }

    #[func]
    fn qa_magic_check(&self) -> GString {
        for event in self.probe_trace.iter().flatten() {
            if let Event::Check(r) = event {
                if matches!(
                    r.skill,
                    dungeon_core::Skill::Witchcraft | dungeon_core::Skill::Lore
                ) {
                    let outcome = match (r.critical, r.fumble, r.success) {
                        (true, ..) => "critical",
                        (_, true, _) => "fumble",
                        (_, _, true) => "success",
                        _ => "failure",
                    };
                    return GString::from(
                        format!("{} {}/{} {outcome}", r.skill.name(), r.total, r.target).as_str(),
                    );
                }
            }
        }
        GString::new()
    }

    #[func]
    fn qa_combat_frame(&self) -> GString {
        GString::from(self.feedback.sample().as_str())
    }

    #[func]
    fn qa_magic_frame(&self) -> GString {
        GString::from(self.feedback.magic.as_ref().map_or("", |m| m.stage()))
    }

    #[func]
    fn qa_probe_events(&self) -> GString {
        let events = self.probe_trace.as_deref().unwrap_or_default();
        GString::from(crate::qa::probe_events(events).as_str())
    }

    #[func]
    fn qa_combat_rolls(&self) -> i32 {
        self.probe_trace
            .iter()
            .flatten()
            .filter(|event| matches!(event, Event::Attack(_)))
            .count() as i32
    }

    /// New looters wake in the field beside the first barrow instead of
    /// in camp. The test scripts for the barrows ask for this.
    #[func]
    fn start_in_the_field(&mut self) {
        self.field_start = true;
    }

    /// New looters wake in camp as in a game, but the trail leads to the
    /// small practice field, where the test scripts know every step.
    #[func]
    fn use_practice_field(&mut self) {
        self.practice = true;
    }

    /// The next field is made in the far ring of the region, where the
    /// deepest dead are. For the test scripts, until the road there is
    /// built.
    #[func]
    fn use_far_field(&mut self) {
        self.ring = "far".to_string();
        self.lone = true;
    }

    /// Puts the looter at the trailhead of a cairn scatter laid out by one
    /// lie of the land, all of it known. Its line, or nothing if there is
    /// no such lie. For the test scripts.
    #[func]
    fn qa_lie(&mut self, id: GString) -> GString {
        let id = id.to_string();
        let Some(lie) = dungeon_core::lie::lies().iter().find(|l| l.id == id) else {
            return GString::new();
        };
        let params = dungeon_core::FieldParams {
            profile: "cairn_scatter".to_string(),
            lie: id,
            ..dungeon_core::FieldParams::default()
        };
        let who = Background::Thief;
        self.world = World::new_game_in(
            self.seed,
            "Ansa",
            who.character(),
            Some(who),
            &params,
            &mut |_| {},
        );
        self.world.qa_know_the_surface();
        self.qa_look_again();
        GString::from(lie.line.as_str())
    }

    /// Stands the looter by the nearest ground of a kind on the surface:
    /// "water", "bog", "heather", "road". For the test scripts.
    #[func]
    fn qa_stand_by_ground(&mut self, kind: GString) -> bool {
        let found = self.world.qa_stand_by_ground(&kind.to_string());
        self.qa_look_again();
        found
    }

    fn qa_look_again(&mut self) {
        self.ground_stale = true;
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.refresh_ui();
    }

    /// The next game is the deep field alone, with the deep under it. For
    /// the test scripts.
    #[func]
    fn use_deep_field(&mut self) {
        self.ring = "far".to_string();
        self.profile = "deep_field".to_string();
        self.lone = true;
    }

    /// How the deep stands (13e), after "open", "stair", "down" or "hall"
    /// if one is given: for the test scripts.
    #[func]
    fn depths_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_depths(&what) else {
                return GString::from(format!("could not {what}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.depths_line().as_str())
    }

    /// How the Wyrm stands; "hall N", "breathe" or "hurt N" first, for
    /// the test scripts (see `World::qa_the_wyrm`).
    #[func]
    fn wyrm_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_the_wyrm(&what) else {
                return GString::from(format!("could not {what}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.wyrm_line().as_str())
    }

    /// How the ways past the Wyrm stand; "pillars N", "anchors N",
    /// "roof", "pillar" or "anchor" first, for the test scripts (see
    /// `World::qa_ways`).
    #[func]
    fn ways_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_ways(&what) else {
                return GString::from(format!("could not {what}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.ways_line().as_str())
    }

    /// How it goes with the princess; "chains", "carry", "down" or
    /// "out" first, for the test scripts (see `World::qa_steal`).
    #[func]
    fn steal_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_steal(&what) else {
                return GString::from(format!("could not {what}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.steal_line().as_str())
    }

    /// Who came to the end; "strength N", "trust N", "letters",
    /// "region", "gather", "keepers", "mouth", "come", "her", "begin" or
    /// "bargain" first, for the test scripts (see `World::qa_gathering`).
    #[func]
    fn gathering_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_gathering(&what) else {
                return GString::from(format!("could not {what}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.gathering_line().as_str())
    }

    /// The world after the ending, for the test scripts: an ending's key,
    /// "learn" or "meet" first (see `World::qa_after`).
    #[func]
    fn after_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_after(&what) else {
                return GString::from(format!("could not {what}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        let music = self
            .audio
            .playing()
            .map_or("none".to_string(), |c| format!("{c:?}"));
        GString::from(format!("{} music {music}", self.world.after_line()).as_str())
    }

    /// The doom clock and the ending, for the test scripts: "" reports;
    /// otherwise as `World::qa_ending`, then " screen <bool>".
    #[func]
    fn ending_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_ending(&what) else {
                return GString::from(format!("could not {what}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(
            format!("{} screen {}", self.world.ending_line(), self.ending_open()).as_str(),
        )
    }

    /// The next game is one maze field with no region round it, as the
    /// test scripts written before the region knew it.
    #[func]
    fn use_lone_field(&mut self) {
        self.lone = true;
    }

    /// How the encyclopedia stands: "closed", or "open" and the article
    /// on show. "search <words>" types into its search box and
    /// "article <id>" opens one as a link would. For the test scripts.
    #[func]
    fn codex_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if let Some(codex) = &mut self.codex {
            if let Some(words) = what.strip_prefix("search ") {
                codex.bind_mut().type_search(words.into());
            } else if let Some(id) = what.strip_prefix("article ") {
                codex.bind_mut().open_article(id.into());
            }
        }
        match &self.codex {
            Some(c) if c.is_visible() => {
                GString::from(format!("open {}", c.bind().shown()).as_str())
            }
            _ => "closed".into(),
        }
    }

    /// The chapters and groups of the encyclopedia's index that stand
    /// open. For the test scripts.
    #[func]
    fn codex_folds(&self) -> GString {
        self.codex
            .as_ref()
            .map_or(GString::new(), |c| c.bind().unfolded())
    }

    /// How the region stands: the field in hand, how many are known and
    /// walked, the files of the fields left behind, and what the map
    /// shows if it is open. With "learn" the way to the next field is
    /// known first; with "map" the map is opened as at the signpost.
    /// For the test scripts.
    #[func]
    fn region_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if what == "learn" {
            self.world.learn_next_field();
        }
        if what == "map" {
            self.open_region();
        }
        // "meet N": the Nth thing that can happen on the way happens now.
        // "quiet": nothing more happens there on its own.
        if what == "quiet" || what.starts_with("meet ") {
            let events = self.world.qa_country(&what);
            for event in events {
                match event {
                    Event::Message(text) => self.log(&text),
                    Event::Dialogue(topic) => self.open_dialogue(topic, None),
                    _ => {}
                }
            }
            self.refresh_country();
        }
        let Some(region) = self.world.region() else {
            return GString::from("no region");
        };
        let here = region.current();
        let files = dungeon_core::save::FieldShelf::new(self.save_dir()).sizes();
        let shown = match &self.region_map {
            Some(map) if map.is_visible() => format!("open {}", map.bind().line()),
            _ => "shut".to_string(),
        };
        let line = format!(
            "here {} {} ({}, {}) known {} walked {} files {} trail {} map {shown}",
            region.here,
            here.name,
            here.kind(),
            here.ring_name(),
            region.slots.iter().filter(|s| s.known).count(),
            region.slots.iter().filter(|s| s.visited).count(),
            files.len(),
            self.world.trail_turns(),
        );
        GString::from(line.as_str())
    }

    /// For the scripted runs: the settings in a line, and the options
    /// screen worked by name: "open", "close", "select N", "key NAME"
    /// (a key on the screen), "play NAME" (the key play reads for it),
    /// "reset" (every setting back as it began).
    #[func]
    fn options_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        let (verb, rest) = what.split_once(' ').unwrap_or((what.as_str(), ""));
        match verb {
            "open" => self.open_options(),
            "close" => {
                if let Some(mut options) = self.options.clone() {
                    if options.bind_mut().key(Key::ESCAPE, false) == Outcome::Close {
                        self.close_options();
                    }
                }
            }
            "select" => {
                if let Some(options) = &mut self.options {
                    options.bind_mut().select(rest.parse().unwrap_or(0));
                }
            }
            "key" => {
                let key = godot::classes::Os::singleton().find_keycode_from_string(rest);
                if let Some(mut options) = self.options.clone() {
                    let outcome = options.bind_mut().key(key, false);
                    // As the deferred word from the screen will.
                    let settings = options.bind().settings.clone();
                    self.settings_changed(settings);
                    if outcome == Outcome::Close {
                        self.close_options();
                    }
                }
            }
            "play" => {
                let key = godot::classes::Os::singleton().find_keycode_from_string(rest);
                return GString::from(
                    self.play_key(key)
                        .map_or("none".to_string(), crate::settings::key_name)
                        .as_str(),
                );
            }
            "reset" => {
                self.settings = Settings::default();
                self.apply_settings();
                self.settings.save();
            }
            _ => {}
        }
        let s = &self.settings;
        let moved = s
            .keys
            .iter()
            .zip(crate::settings::BINDINGS.iter())
            .filter(|(k, (_, d))| *k != d)
            .count();
        let screen = self
            .options
            .as_ref()
            .filter(|o| o.is_visible())
            .map_or("closed".to_string(), |o| o.bind().line());
        GString::from(
            format!(
                "text {} contrast {} display {} volume {:?} hints {} moved {} font {} art {} | {}",
                s.text,
                s.contrast,
                s.display,
                s.volume,
                s.hints,
                moved,
                s.font_size(),
                if s.old_art { "old" } else { "new" },
                screen
            )
            .as_str(),
        )
    }

    /// For scripted runs. "out" takes the trail and "sealed" puts the
    /// looter by a closed entrance to exercise the first-time hint.
    #[func]
    fn hints_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if what == "out" {
            if self.world.qa_story("signpost 0") {
                let here = self.world.region().map_or(0, |r| r.here);
                self.act(Action::TakeWay(here as u8));
            }
        } else if what == "sealed" {
            let beside = self
                .world
                .structures()
                .filter(|(_, s)| !s.gone && s.pos.level == 0 && s.kind == StructureKind::Capstone)
                .map(|(_, s)| s.pos.offset(0, 1))
                .find(|p| self.world.is_passable(*p) && self.world.actor_at(*p).is_none());
            if let Some(p) = beside {
                self.world.player_mut().pos = p;
                self.world.refresh_sight();
                self.act(Action::Wait);
            }
        }
        if !what.is_empty() {
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        let boards = self
            .world
            .structures()
            .filter(|(_, s)| {
                !s.gone
                    && s.pos.level == 0
                    && matches!(
                        s.kind,
                        StructureKind::Signpost | StructureKind::DiggersTip(_)
                    )
            })
            .count();
        GString::from(
            format!(
                "shown {} boards {} hints {} surface {}",
                self.world.hints_shown(),
                boards,
                self.settings.hints,
                self.world.player().pos.level == 0
            )
            .as_str(),
        )
    }

    /// For the scripted runs: whether the world forgives. "on" sets the
    /// creation screen's choice; "wake" presses Enter on the death screen.
    #[func]
    fn forgiving_line(&mut self, what: GString) -> GString {
        match what.to_string().as_str() {
            "on" => {
                if let Some(mut creation) = self.creation.clone() {
                    creation.bind_mut().toggle_forgiving();
                }
            }
            "wake" => self.begin_again(),
            // Return to the title before the rescue. Only the saved
            // header can offer Continue, and it reloads the file on disk.
            "menu" => self.open_menu(String::new()),
            _ => {}
        }
        let header = dungeon_core::save::peek(self.save_dir())
            .map(|h| h.line())
            .unwrap_or_default();
        let p = self.world.player();
        GString::from(
            format!(
                "forgiving {} alive {} camp {} wounds {} carried {} dead {} spared {} | {header}",
                self.world.forgiving(),
                p.alive,
                self.world.at_camp(),
                p.health.wounds.len(),
                self.world.carried_items().len(),
                self.world.death().is_some(),
                self.world
                    .legacy()
                    .fallen
                    .iter()
                    .filter(|f| f.rest == dungeon_core::legacy::Rest::Spared)
                    .count(),
            )
            .as_str(),
        )
    }

    /// How the fallen looters of this field lie, and what a looter who
    /// follows them has to spend. With "die" the looter drops dead where
    /// they stand; "body" sets the looter beside the first of the fallen;
    /// "rise" gets that one up; "pass" is a restock of the dead alone.
    /// For the test scripts.
    #[func]
    fn legacy_line(&mut self, what: GString) -> GString {
        match what.to_string().as_str() {
            "die" => {
                let cause = "Killed by a falling script";
                let events = self.world.qa_die(cause);
                self.show_death(self.world.aftermath(&events).as_ref());
            }
            "report" => {
                let text = self
                    .death_page
                    .as_ref()
                    .map(|p| p.bind().words())
                    .unwrap_or_default();
                return GString::from(text.as_str());
            }
            "body" | "rise" => {
                if what == "rise" {
                    self.world.qa_raise_fallen();
                }
                let rise = what == "rise";
                let which = self
                    .world
                    .legacy()
                    .fallen
                    .iter()
                    .rev()
                    .find(|f| {
                        if rise {
                            f.rest == dungeon_core::legacy::Rest::Risen
                        } else {
                            f.rest == dungeon_core::legacy::Rest::Lying
                        }
                    })
                    .map(|f| f.pos);
                if let Some(at) = which {
                    // Beside a body; two steps off something that walks.
                    let far = if rise { 2 } else { 1 };
                    let beside = Dir8::ALL
                        .into_iter()
                        .map(|d| at.offset(d.delta().0 * far, d.delta().1 * far))
                        .find(|p| self.world.is_passable(*p) && self.world.actor_at(*p).is_none());
                    if let Some(beside) = beside {
                        self.world.player_mut().pos = beside;
                        self.world.refresh_sight();
                    }
                }
            }
            _ => {}
        }
        self.refresh_ui();
        GString::from(self.world.legacy_line().as_str())
    }

    /// Where the looter is in the country, for the test scripts.
    #[func]
    fn country_line(&self) -> GString {
        GString::from(self.world.country_line().as_str())
    }

    /// The ground of the open country in hand, for the test scripts, which
    /// can put the looter somewhere on it first (`World::qa_wild`).
    #[func]
    fn wild_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            self.world.qa_wild(&what.to_string());
            self.ground_stale = true;
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
            self.refresh_country();
            if let Some(map) = &mut self.region_map {
                map.bind_mut().choose_here();
            }
        }
        GString::from(self.world.wild_line().as_str())
    }

    /// Which creatures are after which of the living besides the looter,
    /// for the test scripts (`World::strife_line`).
    #[func]
    fn strife_line(&self) -> GString {
        GString::from(self.world.strife_line().as_str())
    }

    /// The barrow hound and the others of `barrow_dead.rs` that are about,
    /// for the test scripts. "soak" pours water where the first pyre-dead
    /// stands. "marked" tells how many creatures Tab would go through.
    #[func]
    fn barrow_dead_line(&mut self, what: GString) -> GString {
        if what == "marked" {
            return GString::from(self.creatures_in_view().len().to_string().as_str());
        }
        if what == "soak" {
            self.world.qa_soak_the_fire();
            self.refresh_ui();
        }
        GString::from(self.world.barrow_dead_line().as_str())
    }

    /// Heavy moves on their way, openings and maimed parts, for the test
    /// scripts (`World::melee_line`).
    #[func]
    fn melee_line(&self) -> GString {
        GString::from(self.world.melee_line().as_str())
    }

    /// Shows the note of a move as if the pointer were on its line, for the
    /// test scripts. Anything below 0 takes it away.
    #[func]
    fn note_move(&mut self, n: i32) {
        if let Some(hud) = &mut self.hud {
            hud.bind_mut().noted = usize::try_from(n).ok();
        }
    }

    /// The moves of the weapon in hand against the marked creature, for the
    /// test scripts: "Lunge: ready; Parting cut: You can't reach that."
    #[func]
    fn moves_line(&self) -> GString {
        let line: Vec<String> = self
            .world
            .weapon_moves()
            .into_iter()
            .map(|m| {
                let why = match self.live_target() {
                    Some(t) => self.world.move_barred(t, m.id),
                    None => Some("nothing is marked".into()),
                };
                format!("{}: {}", m.id.name(), why.unwrap_or("ready".into()))
            })
            .collect();
        GString::from(line.join("; ").as_str())
    }

    /// The animals of the woods here, for the test scripts, which can set
    /// some down or drop one dead first (`World::qa_wildlife`).
    #[func]
    fn wildlife_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            if !self.world.qa_wildlife(&what.to_string()) {
                return GString::from("no room");
            }
            self.refresh_ui();
        }
        GString::from(self.world.wildlife_line().as_str())
    }

    /// Living out in the open country, for the test scripts: see
    /// `World::qa_bushcraft`. Returns `World::bushcraft_line`.
    #[func]
    fn bushcraft_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            self.world.qa_bushcraft(&what.to_string());
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
            }
            self.refresh_ui();
        }
        GString::from(self.world.bushcraft_line().as_str())
    }

    /// Enter on the map of the country, or its first button: walk to the
    /// chosen hexagon, or go into what lies on it.
    #[func]
    fn region_walk(&mut self) {
        let Some(pick) = self.region_map.as_ref().map(|m| m.bind().picked()) else {
            return;
        };
        let here = self.world.country_here();
        let abroad = self.world.abroad().is_some();
        let field = self.world.field_on(pick);
        if pick == here {
            let in_hand = self.world.region().map(|r| r.here);
            match field {
                _ if !abroad => self.close_region(),
                Some(n) if in_hand != Some(n) => self.walk_to_field(n),
                None if dungeon_core::wild::cannot_enter(&self.world).is_none() => {
                    self.onto_the_ground();
                }
                _ => self.act(Action::ComeIn),
            }
            return;
        }
        if !abroad {
            if !self.world.by_signpost() {
                self.log("The ways start at the signpost.");
                self.refresh_ui();
                return;
            }
            if let Some(topic) = self.world.goods_question() {
                self.close_region();
                self.open_dialogue(topic, None);
                return;
            }
        }
        let known = field.filter(|n| self.world.region().is_some_and(|r| r.slots[*n].known));
        let why = self
            .world
            .cannot_walk()
            .or_else(|| known.and_then(|n| self.world.no_way_into(n)));
        if let Some(why) = why {
            self.log(&why);
            self.refresh_ui();
            return;
        }
        let way = dungeon_core::country::map().route(here, pick);
        match (way, &mut self.region_map) {
            (Some((way, _)), Some(map)) => map.bind_mut().walk(way),
            _ => {
                self.log(&dungeon_core::country::words().no_crossing);
                self.refresh_ui();
            }
        }
    }

    /// One stretch of the way is walked on the map: the rules say what it
    /// costs and what comes of it, and the looter goes on if they can.
    #[func]
    fn country_step(&mut self, to: i32) {
        let on_the_way = self.region_map.as_ref().is_some_and(|m| m.bind().walking());
        if !self.playing || self.dialogue_open() || !on_the_way {
            return;
        }
        let to = to as dungeon_core::country::Hex;
        self.act(Action::Cross(to));
        let on = self.world.abroad() == Some(to)
            && !self.dialogue_open()
            && self.world.death().is_none();
        if let Some(map) = &mut self.region_map {
            if on {
                map.bind_mut().walked();
            } else {
                map.bind_mut().halt();
            }
        }
    }

    /// Sleeps out in the country.
    #[func]
    fn country_rest(&mut self) {
        if self
            .region_map
            .as_ref()
            .is_some_and(|m| m.bind().stands_still())
        {
            self.act(Action::Bivouac);
        }
    }

    /// Looks for herbs on the hexagon the looter stands on.
    #[func]
    fn country_forage(&mut self) {
        if self
            .region_map
            .as_ref()
            .is_some_and(|m| m.bind().stands_still())
        {
            self.act(Action::Forage);
        }
    }

    /// The lone tombs and the herbs, for the test scripts, which can put
    /// the looter by one of them first (`World::qa_wayside`).
    #[func]
    fn wayside_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            self.world.qa_wayside(&what.to_string());
            self.ground_stale = true;
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
            self.refresh_country();
            if let Some(map) = &mut self.region_map {
                map.bind_mut().choose_here();
            }
        }
        GString::from(self.world.wayside_line().as_str())
    }

    /// The dead in their graves, for the test scripts, which can put the
    /// looter by one of them first (`World::qa_remains`).
    #[func]
    fn remains_line(&mut self, what: GString) -> GString {
        let line = self.world.qa_remains(&what.to_string());
        if !what.is_empty() {
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(line.as_str())
    }

    /// The stone circle and the tower, for the test scripts, which can put
    /// the looter by one of them first (`World::qa_landmark`).
    #[func]
    fn landmark_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            self.world.qa_landmark(&what.to_string());
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
            self.refresh_country();
            if let Some(map) = &mut self.region_map {
                map.bind_mut().choose_here();
            }
        }
        GString::from(self.world.landmark_line().as_str())
    }

    /// The looter's dog, for the test scripts: does what is asked
    /// (`World::qa_dog`) and says how it is.
    #[func]
    fn dog_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            self.world.qa_dog(&what.to_string());
        }
        GString::from(self.world.dog_state().as_str())
    }

    /// The looter's horses and mules, for the test scripts: does what is
    /// asked (`World::qa_beasts`) and says how they are.
    #[func]
    fn horse_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            for event in self.world.qa_beasts(&what.to_string()) {
                if let Event::Message(line) = event {
                    self.log(&line);
                }
            }
        }
        GString::from(self.world.beasts_state().as_str())
    }

    /// How many tiles a beast is from the looter, for the test scripts.
    #[func]
    fn horse_beside(&self, i: i32) -> Vector2 {
        let here = self.world.player().pos;
        self.world.beast_at(i as usize).map_or(Vector2::ZERO, |at| {
            Vector2::new((at.x - here.x) as f32, (at.y - here.y) as f32)
        })
    }

    /// How many tiles the dog is from the looter, for the test scripts.
    #[func]
    fn dog_beside(&self) -> Vector2 {
        let here = self.world.player().pos;
        self.world.dog_at().map_or(Vector2::ZERO, |at| {
            Vector2::new((at.x - here.x) as f32, (at.y - here.y) as f32)
        })
    }

    /// The households out in the country, for the test scripts: a name puts
    /// the looter on its hexagon of the map, "door" before the door of the
    /// one in hand, and "night", "morning" and "goods" are what they say.
    #[func]
    fn home_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            self.world.qa_home(&what.to_string());
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
            self.refresh_country();
            if let Some(map) = &mut self.region_map {
                map.bind_mut().choose_here();
            }
        }
        GString::from(self.world.homes_line().as_str())
    }

    /// The sunk tombs and what keeps them, for the test scripts, which can
    /// put the looter somewhere in one first (`World::qa_sunk`).
    #[func]
    fn sunk_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            self.world.qa_sunk(&what.to_string());
            self.qa_look_again();
            self.refresh_ui();
        }
        GString::from(&self.world.sunk_line())
    }

    /// The kept houses, for the test scripts, which can put the looter by
    /// one of them or inside it first (`World::qa_delve`).
    #[func]
    fn delve_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            let what = what.to_string();
            self.world.qa_delve(&what);
            self.ground_stale = true;
            // The game speaks of it in its own time, after a turn.
            match what.as_str() {
                "below" | "heart" => self.act(Action::Wait),
                "lift" => {
                    if let Some(lift) = self.world.qa_lift() {
                        self.act(lift);
                    }
                }
                _ => {}
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
            self.refresh_country();
            if let Some(map) = &mut self.region_map {
                map.bind_mut().choose_here();
            }
        }
        GString::from(self.world.delve_line().as_str())
    }

    /// Keeps the map in step with the looter: open while they are out in
    /// the country, shut once they have come in, and up to date.
    fn refresh_country(&mut self) {
        let abroad = self.world.abroad().is_some();
        if !self.playing || self.world.death().is_some() {
            return;
        }
        if abroad && !self.region_open() {
            self.open_region();
        } else if self.region_open() {
            let data = self.region_data();
            let Some(map) = &mut self.region_map else {
                return;
            };
            let mut map = map.bind_mut();
            map.update(data);
            if self.world.road_waits() {
                map.lift();
            }
        }
        if self.world.road_waits() && !self.dialogue_open() {
            self.open_dialogue(dungeon_core::dialogue::Topic::Road, None);
        }
    }

    /// How the hand of the lich in this field stands. For the test
    /// scripts.
    #[func]
    fn hand_line(&self) -> GString {
        GString::from(self.world.hand_line().as_str())
    }

    /// Sets the looter down in sight of the hand ("hall") or beside the
    /// hidden jar its life is kept in ("vessel"): for the
    /// test scripts. False when there is no such place.
    #[func]
    fn go_to_hand(&mut self, place: GString) -> bool {
        let to = match place.to_string().as_str() {
            "vessel" => self.world.hand_vessel().map(|(_, at)| at),
            _ => self.world.hand_threshold(),
        };
        let Some(at) = to else {
            return false;
        };
        self.world.player_mut().pos = at;
        self.world.refresh_sight();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.refresh_ui();
        true
    }

    /// How the looter stands with sorcery. For the test scripts.
    #[func]
    fn sorcery_line(&self) -> GString {
        GString::from(self.world.sorcery_line().as_str())
    }

    /// Teaches the looter a rite by its id ("corpse_light", ...), or
    /// sets their marks with "marks N" or their Witchcraft with
    /// "witchcraft N". For the test scripts.
    #[func]
    fn teach_rite(&mut self, what: GString) -> bool {
        let what = what.to_string();
        if let Some(n) = what.strip_prefix("marks ") {
            self.world.set_marks(n.parse().unwrap_or(0));
            self.refresh_ui();
            return true;
        }
        if let Some(n) = what.strip_prefix("witchcraft ") {
            let rating = n.parse().unwrap_or(0);
            let looter = &mut self.world.player_mut().character;
            return looter.set_skill(dungeon_core::Skill::Witchcraft, rating, i32::MAX);
        }
        match dungeon_core::rite::RiteId::from_id(&what) {
            Some(rite) => {
                self.world.teach(rite);
                true
            }
            None => false,
        }
    }

    /// Chooses the row of the rites screen that holds `label`, as Z and
    /// Enter on it would. For the test scripts.
    #[func]
    fn do_rite(&mut self, label: GString) -> bool {
        self.open_rites();
        if !self.riting {
            return false;
        }
        let label = label.to_string();
        let found = self.camp.as_mut().is_some_and(|c| {
            let mut ui = c.bind_mut();
            ui.choose_containing(&label)
        });
        if found {
            self.camp_deal_now();
        }
        self.close_camp();
        found
    }

    /// Chooses the row of the making screen that holds `label`, as B
    /// and Enter on it would. For the test scripts.
    #[func]
    fn do_make(&mut self, label: GString) -> bool {
        self.open_making();
        if !self.crafting {
            return false;
        }
        let label = label.to_string();
        let found = self.camp.as_mut().is_some_and(|c| {
            let mut ui = c.bind_mut();
            ui.choose_containing(&label)
        });
        if found {
            self.camp_deal_now();
        }
        self.close_camp();
        found
    }

    /// What the looter has read and what it did to them. For the test
    /// scripts.
    #[func]
    fn lore_line(&self) -> GString {
        GString::from(self.world.lore_line().as_str())
    }

    /// Puts a sealed testament of a given roll (1 to 20) in the pack.
    /// For the test scripts.
    #[func]
    fn hand_testament(&mut self, roll: i32) -> bool {
        let got = self.world.hand_testament(roll).is_some();
        self.refresh_ui();
        got
    }

    /// What the looter knows of potions, carries and is under. For the test
    /// scripts.
    #[func]
    fn potion_line(&self) -> GString {
        (&self.world.potion_line()).into()
    }

    /// Gives potions, has them drunk or known, and so on; see
    /// `World::qa_potions`. For the test scripts.
    #[func]
    fn qa_potions(&mut self, what: GString) -> bool {
        let done = self.world.qa_potions(&what.to_string());
        self.refresh_ui();
        done
    }

    /// Does something with the first carried vessel of a potion or thing of
    /// a kind: "drink", "taste", "throw" at a tile so far from the looter,
    /// "decant" or "coat". For the test scripts.
    #[func]
    fn use_potion(&mut self, name: GString, what: GString, dx: i32, dy: i32) -> bool {
        let Some(act) = self
            .world
            .qa_potion_act(&name.to_string(), &what.to_string(), dx, dy)
        else {
            return false;
        };
        self.act(act);
        true
    }

    /// What a carried vessel of a potion is called now, a flask before a
    /// vial. For the test scripts.
    #[func]
    fn potion_name(&self, name: GString) -> GString {
        let name = self.world.qa_potion_name(&name.to_string());
        (&name.unwrap_or_default()).into()
    }

    /// Starts choosing where to throw a carried potion, as its menu line
    /// does. For the test scripts.
    #[func]
    fn start_potion_aim(&mut self, name: GString) -> bool {
        self.world
            .qa_potion_act(&name.to_string(), "throw", 0, 0)
            .is_some_and(|act| self.start_aim(act))
    }

    /// The great traps of the mounds, as `World::qa_piece` tells: "tread"
    /// goes on onto the plate, and "pull" pulls the lever. For the test
    /// scripts.
    #[func]
    fn piece_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        match what.as_str() {
            "" => {}
            "tread" | "pull" => {
                let ask = if what == "pull" { "lever" } else { "tread" };
                if let Some(action) = self.world.qa_piece(ask) {
                    self.refresh_ui();
                    self.act(action);
                }
            }
            _ => {
                self.world.qa_piece(&what);
                self.refresh_ui();
            }
        }
        GString::from(self.world.piece_line().as_str())
    }

    /// Snares set, the flood, levers and the crossbows carried. For the
    /// test scripts.
    #[func]
    fn snare_line(&self) -> GString {
        GString::from(self.world.snare_line().as_str())
    }

    /// Sets a piece of a scripted run by the looter: "smith" gives them
    /// Crafting 6, "spears" a made-safe spear trap a step east, "bow" a
    /// chest a step east with a made-safe crossbow in its lid, "water"
    /// the looter set down in the nearest room that doors can shut with
    /// a flooding stone a step east of them, "walker" a bone-walker three steps
    /// east, "drain" a door of the flooded room opened. For the test
    /// scripts.
    #[func]
    fn lay_snare(&mut self, what: GString) -> bool {
        let done = self.world.lay_snare(&what.to_string());
        self.refresh_ui();
        done
    }

    /// The Leads page and the quest on it. `what` moves the quest on, as
    /// `World::qa_vergevil` tells. For the test scripts.
    #[func]
    fn leads_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_vergevil(&what) else {
                return GString::from("refused");
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.clear_the_ground();
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
        }
        self.refresh_ui();
        let line = format!(
            "{} page {}",
            self.world.vergevil_line(),
            if self.journaling && self.leads_page {
                self.world.leads().len() as i32
            } else {
                -1
            }
        );
        GString::from(line.as_str())
    }

    /// Radnar's quest: `what` moves it on, as `World::qa_elven` tells.
    /// For the test scripts.
    #[func]
    fn cup_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_elven(&what) else {
                return GString::from("refused");
            };
            self.qa_moved(events);
        }
        self.refresh_ui();
        GString::from(self.world.elven_line().as_str())
    }

    /// The riddles and the princess on her feet: `what` moves it on, as
    /// `World::qa_deep_talk` tells. For the test scripts.
    #[func]
    fn deep_talk_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_deep_talk(&what) else {
                return GString::from("refused");
            };
            self.qa_moved(events);
        }
        self.refresh_ui();
        GString::from(self.world.deep_talk_line().as_str())
    }

    /// Who opened the gate: `what` moves it on, as `World::qa_gate`
    /// tells. For the test scripts.
    #[func]
    fn gate_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_gate(&what) else {
                return GString::from("refused");
            };
            self.qa_moved(events);
        }
        self.refresh_ui();
        GString::from(self.world.gate_line().as_str())
    }

    /// The people below: `what` moves it on, as `World::qa_below` tells.
    /// For the test scripts.
    #[func]
    fn below_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_below(&what) else {
                return GString::from("refused");
            };
            self.qa_moved(events);
        }
        self.refresh_ui();
        GString::from(self.world.below_line().as_str())
    }

    /// The Dungeon Blade: `what` moves it on, as `World::qa_blade` tells,
    /// and "field" walks on until the forge is under the looter's feet.
    /// For the test scripts.
    #[func]
    fn blade_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if what == "field" {
            // On from one maze field to the next, to the one with the forge.
            while let Some(to) = self.world.qa_seek_forge() {
                self.walk_to_field(to);
                if self.world.region().is_some_and(|r| r.here != to) {
                    return GString::from("refused");
                }
            }
        } else if !what.is_empty() {
            let Some(events) = self.world.qa_blade(&what) else {
                return GString::from("refused");
            };
            self.qa_moved(events);
        }
        self.refresh_ui();
        GString::from(self.world.blade_line().as_str())
    }

    /// Turns from the leads to what has been read, and back.
    #[func]
    fn turn_journal(&mut self) {
        if self.journaling {
            self.audio.play("page_turn");
            self.leads_page = !self.leads_page;
            self.refresh_journal();
        }
    }

    /// Opens the journal, as U would. For the test scripts.
    #[func]
    fn show_journal(&mut self) -> bool {
        self.open_journal();
        self.journaling
    }

    /// What the looter carries of ingredients and brews, the batch in
    /// hand and whether the drink is on them. For the test scripts.
    #[func]
    fn making_line(&self) -> GString {
        GString::from(self.world.making_line().as_str())
    }

    /// Puts `count` of an item, by its name ("bog herbs"), in the
    /// looter's pack or at their feet. For the test scripts.
    #[func]
    fn hand_item(&mut self, name: GString, count: i32) -> bool {
        let name = name.to_string();
        let Some(kind) = dungeon_core::ItemKind::ALL
            .iter()
            .copied()
            .find(|k| k.name() == name)
        else {
            return false;
        };
        (0..count).all(|_| self.world.give(kind))
    }

    /// Puts a grave good of a make and a grade of work, each by its place
    /// in the list, in the looter's pack, and says what it is and what is
    /// to be seen on it. For the test scripts.
    #[func]
    fn qa_craft(&mut self, kind: GString, make: u32, grade: u32) -> GString {
        use dungeon_core::{craft::Grade, Find, ItemKind, ItemLocation, Make};
        let kind = kind.to_string();
        let found = ItemKind::ALL.iter().find(|k| k.name() == kind);
        let (Some(&kind), Some(bag)) = (found, self.world.player_bag()) else {
            return GString::new();
        };
        let find = Find {
            make: kind.has_make().then_some(Make::ALL[make as usize % 4]),
            work: Some(Grade::ALL[grade as usize % 5]),
            ..Find::plain(kind)
        };
        let Some(id) = self.world.put(find, ItemLocation::Container(bag)) else {
            return GString::new();
        };
        self.refresh_ui();
        let item = self.world.item(id);
        let words = item.craft_words().unwrap_or_default().join(" ");
        GString::from(format!("{}: {words}", item.display_name()).as_str())
    }

    /// Takes everything of one name out of the looter's things. For the
    /// test scripts.
    #[func]
    fn qa_take_away(&mut self, kind: GString) {
        self.world.qa_take_away(&kind.to_string());
        self.refresh_ui();
    }

    /// Place a field find, then take it through the ordinary pickup action.
    #[func]
    fn qa_take_silver(&mut self, count: u32) -> bool {
        use dungeon_core::{Find, ItemKind, ItemLocation, Make};
        let at = self.world.player().pos;
        let before = self.world.purse();
        let Some(id) = self.world.put(
            Find {
                count,
                make: Some(Make::Silver),
                ..Find::plain(ItemKind::Coins)
            },
            ItemLocation::Ground(at),
        ) else {
            return false;
        };
        self.act(Action::Interact(
            InteractionTarget::Item(id),
            Interaction::Take,
        ));
        self.world.purse() == before + count * 10
    }

    /// A named find on the ground, taken through normal inventory handling.
    #[func]
    fn qa_take_treasure(&mut self, jewellery: bool) -> bool {
        use dungeon_core::{Find, ItemKind, ItemLocation, Make};
        let at = self.world.player().pos;
        let pieces: &[ItemKind] = if jewellery {
            &[ItemKind::Ring, ItemKind::Chalice]
        } else {
            &[ItemKind::Figurine]
        };
        for &kind in pieces {
            let make = if jewellery {
                Make::Silver
            } else {
                Make::Copper
            };
            let Some(id) = self.world.put(
                Find {
                    make: Some(make),
                    ..Find::plain(kind)
                },
                ItemLocation::Ground(at),
            ) else {
                return false;
            };
            self.act(Action::Interact(
                InteractionTarget::Item(id),
                Interaction::Take,
            ));
            if !self.world.carried_items().contains(&id) {
                return false;
            }
        }
        true
    }

    /// Whether the looter still lives. For the test scripts.
    #[func]
    fn is_alive(&self) -> bool {
        self.world.player().alive
    }

    /// Alive and not bleeding out on the floor: for the test scripts.
    #[func]
    fn is_standing(&self) -> bool {
        let p = self.world.player();
        p.alive && p.health.dying.is_none()
    }

    /// The looter tries to smash the hand's jar, found or not: for the
    /// test scripts. False when the field has none left.
    #[func]
    fn smash_vessel(&mut self) -> bool {
        let Some((jar, _)) = self.world.hand_vessel() else {
            return false;
        };
        self.perform(InteractionTarget::Structure(jar), Interaction::Smash);
        true
    }

    /// The mouth of the nearest mound in the given state ("sealed",
    /// "buried", "plundered", "collapsed", or "any") that the looter has
    /// not been named yet: for the test scripts. `(-1, -1)` when none.
    #[func]
    fn mound_near(&self, state: GString) -> Vector2i {
        let wanted = match state.to_string().as_str() {
            "sealed" => Some(MoundState::Sealed),
            "buried" => Some(MoundState::Buried),
            "plundered" => Some(MoundState::Plundered),
            "collapsed" => Some(MoundState::Collapsed),
            _ => None,
        };
        let here = self.world.player().pos;
        self.world
            .mounds()
            .iter()
            .filter(|(_, state)| wanted.is_none_or(|w| w == *state))
            .min_by_key(|(at, _)| at.distance(here))
            .map_or(Vector2i::new(-1, -1), |(at, _)| Vector2i::new(at.x, at.y))
    }

    /// One step toward a cell of the looter's level, around whatever is
    /// in the way: for the test scripts. False when there, or beside it
    /// with the cell itself shut, or when no way is known.
    #[func]
    fn walk_toward(&mut self, x: i32, y: i32) -> bool {
        let here = self.world.player().pos;
        let goal = GridPos::new(here.level, x, y);
        if here == goal {
            return false;
        }
        let step = if here.is_adjacent(goal) && self.world.is_passable(goal) {
            Some((x, y))
        } else {
            // A shut door is a way: walking into it opens it.
            dungeon_core::path::first_step((here.x, here.y), (x, y), 60_000, |cx, cy| {
                let at = GridPos::new(here.level, cx, cy);
                self.world.is_passable(at)
                    || self.world.levels[here.level]
                        .cell(cx, cy)
                        .is_some_and(|cell| {
                            cell.structures
                                .iter()
                                .all(|s| self.world.structure(*s).kind == StructureKind::Door)
                                && cell.tile.is_walkable()
                        })
            })
        };
        let Some((sx, sy)) = step else {
            return false;
        };
        let Some(dir) = Dir8::ALL
            .into_iter()
            .find(|d| d.delta() == (sx - here.x, sy - here.y))
        else {
            return false;
        };
        self.act(Action::Move(dir));
        // A step, or a door opened, or a blow struck: all are progress.
        self.playing
    }

    /// Sets the looter beside the nearest stair down from the upper crypt,
    /// whether to a lower cairn or a maze. Returns its cell or `(-1, -1)`
    /// when the field has none.
    #[func]
    fn stand_by_maze_stair(&mut self) -> Vector2i {
        let none = Vector2i::new(-1, -1);
        let Some(level) = self.world.levels.get(1) else {
            return none;
        };
        let here = self.world.player().pos;
        let mut best: Option<(i32, i32)> = None;
        for y in 0..level.height {
            for x in 0..level.width {
                if level.tile(x, y) == dungeon_core::Tile::StairsDown {
                    let d = (x - here.x).abs().max((y - here.y).abs());
                    if best.is_none_or(|(bx, by)| d < (bx - here.x).abs().max((by - here.y).abs()))
                    {
                        best = Some((x, y));
                    }
                }
            }
        }
        let Some((x, y)) = best else {
            return none;
        };
        let stair = GridPos::new(1, x, y);
        let Some(beside) = Dir8::ALL
            .into_iter()
            .map(|d| stair.offset(d.delta().0, d.delta().1))
            .find(|p| self.world.is_passable(*p))
        else {
            return none;
        };
        self.world.player_mut().pos = beside;
        self.world.refresh_sight();
        self.refresh_ui();
        Vector2i::new(x, y)
    }

    /// From the upper stair, stage a view of a real lower bridge without
    /// stepping onto it and rolling a balance check.
    #[func]
    fn stand_by_lower_bridge(&mut self) -> bool {
        use dungeon_core::stamp::DIR4;

        let w = &mut self.world;
        let level = w.player().pos.level + 1;
        if !w.is_lower_cairn_level(level) {
            return false;
        }
        let map = &w.levels[level];
        let beside = |p: GridPos| DIR4.into_iter().map(move |(dx, dy)| p.offset(dx, dy));
        let site = (0..map.height)
            .flat_map(|y| (0..map.width).map(move |x| GridPos::new(level, x, y)))
            .filter(|&p| w.is_span(p))
            .find_map(|span| {
                let gap = beside(span).find(|&p| w.is_chasm(p))?;
                let bank = beside(span)
                    .find(|&p| !w.is_span(p) && w.is_passable(p) && w.actor_at(p).is_none())?;
                Some((bank, span, gap))
            });
        let Some((bank, span, gap)) = site else {
            return false;
        };
        w.player_mut().pos = bank;
        w.refresh_sight();
        let visible = w.is_visible(span) && w.is_visible(gap);
        self.qa_look_again();
        visible
    }

    /// The cursor is somewhere new: is there a known way to it?
    #[func]
    fn map_cursor_moved(&mut self) {
        let Some(mut map) = self.map.clone() else {
            return;
        };
        let (x, y) = map.bind().cursor;
        let route = self.world.route_to(x, y).unwrap_or_default();
        map.bind_mut().route = route;
        map.queue_redraw();
    }

    /// Rolls the map up and sets out for the cursor.
    #[func]
    fn map_walk(&mut self) {
        let Some(map) = self.map.clone() else {
            return;
        };
        let (x, y) = map.bind().cursor;
        self.close_map();
        self.act(Action::Travel(x, y));
    }

    /// The map's cursor, zoom and whether it is open: for the test
    /// scripts.
    #[func]
    fn map_line(&self) -> GString {
        let line = match &self.map {
            Some(map) if map.is_visible() => {
                let m = map.bind();
                format!(
                    "open step {} cursor {},{} route {} marks {}",
                    m.step(),
                    m.cursor.0,
                    m.cursor.1,
                    m.route.len(),
                    self.world.marks().len()
                )
            }
            _ => format!(
                "shut marks {} walking {} chunks {}",
                self.world.marks().len(),
                self.world.walk().map_or(0, |t| t.left()),
                self.chunks_kept()
            ),
        };
        GString::from(line.as_str())
    }

    /// Puts the map's cursor on a tile: for the test scripts.
    #[func]
    fn map_point(&mut self, x: i32, y: i32) {
        if let Some(map) = &mut self.map {
            map.bind_mut().go_to((x, y));
        }
        self.map_cursor_moved();
    }

    /// What the player can read at the gate, on the map or inside the crypt.
    #[func]
    fn burial_line(&self) -> GString {
        if let Some(map) = self.map.as_ref().filter(|map| map.is_visible()) {
            return GString::from(map.bind().under_cursor().as_str());
        }
        if self.world.player().pos.level == 0 {
            return GString::from(self.burial_caption().unwrap_or_default().as_str());
        }
        self.status_label
            .as_ref()
            .map(|label| label.get_text())
            .unwrap_or_default()
    }

    /// How the nearest of one of the deep dead stands ("wraith",
    /// "bone_heap", "blood_bound"); with `banish`, they are taken off
    /// the field first. For the test scripts.
    #[func]
    fn deep_line(&mut self, what: GString, banish: bool) -> GString {
        let Some(kind) = ActorKind::from_id(&what.to_string()) else {
            return GString::new();
        };
        let line = self.world.deep_line(kind, banish);
        self.world.refresh_sight();
        self.refresh_ui();
        GString::from(line.as_str())
    }

    /// How the nearest barrow lord stands. For the test scripts.
    #[func]
    fn lord_line(&self) -> GString {
        GString::from(self.world.lord_line().as_str())
    }

    /// The puzzle vaults in a line. For the test scripts.
    #[func]
    fn puzzle_line(&self) -> GString {
        GString::from(self.world.puzzle_line().as_str())
    }

    /// Sets the looter down beside a part of the first puzzle of a kind
    /// ("offering", "dark", "levers", "gaze", "plinth", "name"): its
    /// "door", "altar", "painting", "lever0", "lever1", "statue0" and on,
    /// "mosaic", "plinth", "carving0" and on. For the test scripts. False
    /// when the field has no such puzzle.
    #[func]
    fn go_to_puzzle(&mut self, kind: GString, part: GString) -> bool {
        let Some(at) = self.world.puzzle_spot(&kind.to_string(), &part.to_string()) else {
            return false;
        };
        self.world.player_mut().pos = at;
        self.world.refresh_sight();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.refresh_ui();
        true
    }

    /// Stands the looter by a part of the first puzzle of a kind and
    /// does there the thing whose label begins so, at that part and no
    /// other. For the test scripts.
    #[func]
    fn work_puzzle(&mut self, kind: GString, part: GString, label: GString) -> bool {
        let (kind, part, label) = (kind.to_string(), part.to_string(), label.to_string());
        let Some(id) = self.world.puzzle_part(&kind, &part) else {
            return false;
        };
        if !self.go_to_puzzle(GString::from(kind.as_str()), GString::from(part.as_str())) {
            return false;
        }
        let at = self.world.structure(id).pos;
        let found = self
            .world
            .interactions_at(at)
            .into_iter()
            .find(|(target, action)| {
                *target == InteractionTarget::Structure(id) && action.label().starts_with(&label)
            });
        match found {
            Some((target, action)) => {
                self.perform(target, action);
                true
            }
            None => false,
        }
    }

    /// Lays a puzzle of every kind the field has none of. For the test
    /// scripts.
    #[func]
    fn puzzle_of_each(&mut self) -> bool {
        self.world.puzzle_of_each()
    }

    /// Lifts the treasure off the nearest plinth, with a like weight
    /// left in its place or without. For the test scripts.
    #[func]
    fn lift_treasure(&mut self, stand_in: bool) -> bool {
        let Some(treasure) = self.world.plinth_treasure(stand_in) else {
            return false;
        };
        self.act(Action::MoveItem(
            treasure,
            dungeon_core::action::ItemDest::Ground,
        ));
        true
    }

    /// Lays the gifts of the nearest offering puzzle on its altar, in
    /// the painted order or backwards. For the test scripts.
    #[func]
    fn lay_gifts(&mut self, right: bool) -> bool {
        let done = self.world.lay_gifts(right);
        self.refresh_ui();
        done
    }

    /// Sets the looter down by the testament stone of the nearest lord
    /// ("stone") and reads it, or just inside its hall ("hall"): for
    /// the test scripts. False when there is no such place.
    #[func]
    fn go_to_lord(&mut self, place: GString) -> bool {
        let to = match place.to_string().as_str() {
            "stone" => self.world.lord_stone().map(|(stone, at)| (Some(stone), at)),
            _ => self.world.lord_threshold().map(|at| (None, at)),
        };
        let Some((stone, at)) = to else {
            return false;
        };
        self.world.player_mut().pos = at;
        self.world.refresh_sight();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        if let Some(stone) = stone {
            self.perform(InteractionTarget::Structure(stone), Interaction::Examine);
        }
        self.refresh_ui();
        true
    }

    /// Face a real hidden feature from inside the room it belongs to.
    /// The side chamber has a burial across the threshold, outside the
    /// parent room. A coffin inside a room by a short passage won't do.
    /// "glance" starts one step outside passive range at an unvisited wall.
    #[func]
    fn stand_by_discovery(&mut self, what: GString) -> Vector2i {
        let w = &self.world;
        let what = what.to_string();
        let wanted = match what.as_str() {
            "stone" | "glance" => StructureKind::Flagstone,
            "niche" => StructureKind::Niche,
            "chamber" => StructureKind::SecretDoor,
            _ => return Vector2i::new(-1, -1),
        };
        let site = w.structures().find_map(|(_, s)| {
            let p = s.pos;
            let level = &w.levels[p.level];
            if !s.hidden || s.gone || s.kind != wanted || p.level != 1 {
                return None;
            }
            if wanted != StructureKind::SecretDoor
                && !matches!(level.tile(p.x, p.y), dungeon_core::Tile::Wall(_))
            {
                return None;
            }
            let room = w.rooms().iter().find(|r| r.holds(p))?;
            for (dx, dy) in [(0, 1), (0, -1), (-1, 0), (1, 0)] {
                let at = p.offset(dx, dy);
                if !room.holds(at) || !w.is_passable(at) || w.actor_at(at).is_some() {
                    continue;
                }
                if what == "glance" {
                    if w.is_remembered(p)
                        || !(1..=3).all(|n| {
                            let q = p.offset(dx * n, dy * n);
                            room.holds(q)
                                && w.is_passable(q)
                                && level.tile(q.x, q.y).level_change().is_none()
                                && w.actor_at(q).is_none()
                                && !w.traps().iter().any(|t| t.pos == q && t.is_armed())
                        })
                    {
                        continue;
                    }
                    return Some((p.offset(dx * 3, dy * 3), p));
                }
                if wanted == StructureKind::SecretDoor {
                    let grave = p.offset(-2 * dx, -2 * dy);
                    if room.holds(grave)
                        || !level.cell(grave.x, grave.y).is_some_and(|c| {
                            c.structures.iter().any(|&id| {
                                let st = w.structure(id);
                                st.kind == StructureKind::Sarcophagus && st.burial.is_some()
                            })
                        })
                    {
                        continue;
                    }
                }
                return Some((at, p));
            }
            None
        });
        let Some((at, p)) = site else {
            return Vector2i::new(-1, -1);
        };
        self.show_chamber(at);
        Vector2i::new(p.x, p.y)
    }

    /// The disturbance shown in the strip, or -1 outside a crypt.
    #[func]
    fn qa_cairn_disturbance(&self) -> i32 {
        self.world.cairn_disturbance().map_or(-1, |n| n as i32)
    }

    /// Fills the disturbance of the crypt the looter is in up to a score,
    /// and says who is up in it.
    #[func]
    fn roused_line(&mut self, level: i64) -> GString {
        if level >= 0 {
            self.world.qa_stir(level as u32);
            self.refresh_ui();
        }
        let here = self.world.player().pos;
        let up: Vec<&str> = self
            .world
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.pos.level == here.level
                    && a.pos.distance(here) < 14
                    && a.mind.state == dungeon_core::ai::State::Hunting
            })
            .map(|(_, a)| a.kind.name())
            .collect();
        let line = format!(
            "disturbance {} up {}",
            self.world.cairn_disturbance().map_or(-1, |n| n as i32),
            up.join(", ")
        );
        GString::from(line.as_str())
    }

    /// Stage a throw on open ground in the current chamber. The next
    /// ordinary turn chooses ammunition, moves it and plays the attack.
    #[func]
    fn qa_poltergeist(&mut self) -> bool {
        let w = &mut self.world;
        let here = w.player().pos;
        // Keep the throwing pose above the log even at double zoom.
        let place = (-5..=5)
            .flat_map(|x| (-3..=2).map(move |y| here.offset(x, y)))
            .filter(|&p| {
                w.is_visible(p)
                    && w.zone_at(p) == w.zone_at(here)
                    && w.is_passable(p)
                    && w.actor_at(p).is_none()
                    && w.levels[p.level]
                        .cell(p.x, p.y)
                        .is_some_and(|c| !c.has_entities())
                    && dungeon_core::path::line_clear((p.x, p.y), (here.x, here.y), |x, y| {
                        w.blocks_sight(GridPos::new(here.level, x, y))
                    })
            })
            .max_by_key(|&p| (here.distance(p), p.x, -(p.y - here.y).abs()));
        place.is_some_and(|p| {
            w.spawn_actor(dungeon_core::ActorKind::Poltergeist, p)
                .is_some()
                && w.spawn_item(
                    dungeon_core::ItemKind::Ring,
                    dungeon_core::ItemLocation::Ground(p),
                )
                .is_some()
        })
    }

    /// Report what the looter can see and use at the chosen wall or
    /// burial. If X offered several choices, report the actual menu key.
    #[func]
    fn discovery_line(&self, tile: Vector2i) -> GString {
        let w = &self.world;
        let p = GridPos::new(w.player().pos.level, tile.x, tile.y);
        if !w.is_visible(p) {
            return GString::from("unseen");
        }
        if w.noticed_walls().any(|wall| wall == p) {
            return GString::from("noticed");
        }
        let Some((_, s)) = w.structures().find(|(_, s)| s.pos == p && !s.gone) else {
            return GString::from("missing");
        };
        if s.hidden {
            let centre = crate::feedback::center(p);
            return GString::from(
                if w.interactions_at(p).is_empty()
                    && !w.is_passable(p)
                    && self.pointed_at(centre).is_none()
                {
                    "hidden"
                } else {
                    "exposed"
                },
            );
        }
        if let Some((c, at)) = self.open_storage {
            if at == p && self.inventory_visible() && w.storage_in_reach(c) {
                return GString::from(if w.container(c).is_empty() {
                    "empty"
                } else {
                    "loot"
                });
            }
        }
        let Some(choice) = w.default_interaction(p) else {
            return GString::from("unavailable");
        };
        if let Some(i) = self.choices.iter().position(|&a| a == choice).or_else(|| {
            self.choice_groups
                .iter()
                .position(|(g, _)| g.contains(&choice))
        }) {
            return GString::from((i + 1).to_string().as_str());
        }
        GString::from(match (s.kind, choice.1) {
            (StructureKind::Door, Interaction::Close) if w.is_passable(p) => "open",
            (StructureKind::Sarcophagus, Interaction::Open) if s.burial.is_some() => "burial",
            (StructureKind::Door, Interaction::Open)
            | (StructureKind::Niche | StructureKind::Flagstone, Interaction::Rummage) => "revealed",
            _ => "blocked",
        })
    }

    /// Compare a mound and the landing directly below it without a long walk.
    #[func]
    fn stand_at_crypt(&mut self, wanted: GString, inside: bool) -> GString {
        let wanted = wanted.to_string();
        let found = self
            .world
            .mounds()
            .iter()
            .enumerate()
            .find_map(|(i, &(mouth, _))| {
                let info = self.world.mound_info(i)?;
                let foot = GridPos::new(1, mouth.x, mouth.y);
                let name = crate::crypt::size_name(&self.world, foot)?;
                if name != wanted
                    || self.world.zone_at(foot) != self.world.zone_at(mouth)
                    || self.world.levels[1].tile(foot.x, foot.y) != dungeon_core::Tile::StairsUp
                    || !self.world.is_passable(mouth.offset(0, 1))
                    || self.world.actor_at(foot).is_some()
                {
                    return None;
                }
                let style = crate::crypt::Style::from_mound(info);
                let atlas = self.art.sheet(style.sheet())?;
                if atlas.get_width() != 288 || atlas.get_height() != 768 {
                    return None;
                }
                self.art.sheet(style.hill())?;
                Some((if inside { foot } else { mouth.offset(0, 1) }, name))
            });
        let Some((at, name)) = found else {
            return GString::new();
        };
        self.show_chamber(at);
        GString::from(name)
    }

    /// Stand beside a generated false grave, then beside its still-hidden
    /// coffin. The smoke script must pry and search with the normal controls.
    #[func]
    fn stand_by_decoy(&mut self, real: bool) -> Vector2i {
        let w = &self.world;
        let beside = |target: GridPos| {
            dungeon_core::stamp::DIR4
                .into_iter()
                .map(|(dx, dy)| target.offset(dx, dy))
                .find(|&at| {
                    w.zone_at(at) == w.zone_at(target)
                        && w.is_passable(at)
                        && w.actor_at(at).is_none_or(|id| id == ActorId::PLAYER)
                        && !w.traps().iter().any(|trap| trap.pos == at)
                })
        };
        let found = w.mounds().iter().find_map(|&(mouth, _)| {
            let pair = w.burial_profile_at(mouth)?.decoy?;
            let grave = w.structure(pair.false_grave);
            let coffin = w.structure(pair.coffin);
            if grave.gone || coffin.gone || !coffin.hidden {
                return None;
            }
            let spot = beside(coffin.pos)?;
            if real {
                (grave.state == OpenState::Open && grave.pos.is_adjacent(w.player().pos))
                    .then_some((spot, coffin.pos))
            } else {
                let at = beside(grave.pos)?;
                (grave.state == OpenState::Closed && w.actor_at(grave.pos).is_none())
                    .then_some((at, grave.pos))
            }
        });
        let Some((at, target)) = found else {
            return Vector2i::new(-1, -1);
        };
        self.show_chamber(at);
        Vector2i::new(target.x, target.y)
    }

    /// The comparison sheet uses one octagon per style. Find a matching
    /// chamber in the generated field, even when it is off the entry stair.
    #[func]
    fn stand_in_crypt_octagon(&mut self, size: GString) -> bool {
        use dungeon_core::picture::ChamberArt;
        let size = size.to_string();
        let spot = self.world.pictures().iter().find_map(|p| {
            if p.level != 1
                || !matches!(
                    p.art,
                    ChamberArt::Octagon | ChamberArt::OctagonOpen | ChamberArt::OctagonPassage
                )
            {
                return None;
            }
            let at = GridPos::new(1, p.x + 4, p.y + 5);
            (crate::crypt::size_name(&self.world, at) == Some(size.as_str())
                && self.world.actor_at(at).is_none()
                && self.world.is_passable(at))
            .then_some(at)
        });
        let Some(at) = spot else { return false };
        self.show_chamber(at);
        true
    }

    /// Sets the looter down inside the first chamber drawn from the
    /// named picture ("octagon", "octagon_passage", "hall"): for the
    /// test scripts. False when the field has none.
    #[func]
    fn stand_in_chamber(&mut self, picture: GString) -> bool {
        let Some(at) = self.world.picture_spot(&picture.to_string()) else {
            return false;
        };
        self.show_chamber(at);
        true
    }

    fn show_chamber(&mut self, at: GridPos) {
        self.world.player_mut().pos = at;
        self.world.refresh_sight();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.refresh_ui();
    }

    /// Stands the looter just inside the way into a hand-made tomb of
    /// this field, by its id, or beside a part of it ("mothers_ear ear"):
    /// for the test scripts. False where the field has no such tomb.
    #[func]
    fn stand_in_unique(&mut self, id: GString) -> bool {
        let id = id.to_string();
        let spot = match id.split_once(' ') {
            Some((tomb, part)) => self.world.tomb_part_spot(tomb, part),
            None => self.world.tomb_door(&id),
        };
        let Some(at) = spot else {
            return false;
        };
        self.world.player_mut().pos = at;
        self.world.refresh_sight();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.refresh_ui();
        true
    }

    /// Food and water: for the test scripts. "" tells how they stand;
    /// "dawn", "empty" and "water" as `World::qa_provisions` has them.
    #[func]
    fn provisions_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            for event in self.world.qa_provisions(&what) {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.world.refresh_sight();
            self.refresh_ui();
        }
        GString::from(self.world.provisions_line().as_str())
    }

    /// The dead that claim their goods, for the test scripts: "wight"
    /// sets one hunting the looter, "talk" speaks with the nearest,
    /// "give", "keep" and "rest" answer it; "" reads how it stands.
    #[func]
    fn dead_line(&mut self, what: GString) -> GString {
        use dungeon_core::faction::Approach;
        match what.to_string().as_str() {
            "" => {}
            "talk" => {
                let here = self.world.player().pos;
                let wight = self
                    .world
                    .actors()
                    .filter(|(id, _)| self.world.can_parley_dead(*id))
                    .min_by_key(|(_, a)| a.pos.distance(here))
                    .map(|(id, _)| id);
                if let Some(id) = wight {
                    self.act(Action::Interact(
                        InteractionTarget::Actor(id),
                        Interaction::Parley,
                    ));
                }
            }
            "give" => self.act(Action::Parley(Approach::GiveBack)),
            "keep" => self.act(Action::Parley(Approach::KeepOne)),
            "rest" => self.act(Action::Parley(Approach::WordsOfRest)),
            other => {
                for event in self.world.qa_dead(other) {
                    if let Event::Message(text) = event {
                        self.log(&text);
                    }
                }
                self.world.refresh_sight();
                self.refresh_ui();
            }
        }
        GString::from(self.world.dead_line().as_str())
    }

    /// What the looter wears and looks like, for the test scripts: the
    /// words of `World::qa_dress`.
    #[func]
    fn clothes_line(&mut self, what: GString) -> GString {
        let said = self.world.qa_dress(&what.to_string());
        self.refresh_ui();
        GString::from(said.as_str())
    }

    /// The page of looks in character creation, for the test scripts:
    /// "open", "random", "theirs", or a part and a step ("Hair 2").
    #[func]
    fn looks_line(&mut self, what: GString) -> GString {
        let Some(creation) = &mut self.creation else {
            return GString::new();
        };
        GString::from(creation.bind_mut().qa_look(&what.to_string()).as_str())
    }

    /// Climbing and looking gear, for the test scripts: "" reads it, the
    /// rest as `World::qa_gear` has them.
    #[func]
    fn gear_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            for event in self.world.qa_gear(&what) {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.refresh_ui();
        }
        GString::from(self.world.gear_line().as_str())
    }

    /// The bars, the hands and the minimap, for the test scripts: "fill"
    /// hangs a knife and a draught at the belt first. Reads "belt N main
    /// KIND off KIND mini BOOL stamina S dread D".
    #[func]
    fn hud_line(&mut self, what: GString) -> GString {
        match what.to_string().as_str() {
            "fill" => self.world.qa_fill_belt(),
            "work" => {
                self.world.qa_start_work();
            }
            _ => {}
        }
        self.refresh_ui();
        let p = self.world.player();
        let hand = |slot: dungeon_core::EquipSlot| {
            p.equipment[slot.index()].map_or("none".to_string(), |i| {
                self.world.item(i).kind.name().replace(' ', "_")
            })
        };
        let mini = self.hud.as_ref().is_some_and(|h| h.bind().mini);
        GString::from(
            format!(
                "belt {} main {} off {} mini {mini} stamina {} dread {} work {}",
                self.world.belt_items().len(),
                hand(dungeon_core::EquipSlot::MainHand),
                hand(dungeon_core::EquipSlot::OffHand),
                p.stamina,
                p.dread,
                self.world
                    .task_progress()
                    .map_or("none".to_string(), |t| format!("{}/{}", t.done, t.total))
            )
            .as_str(),
        )
    }

    /// Stands the looter beside one of the camp's people, for the test
    /// scripts. Whether there was somewhere to stand.
    fn stand_by(&mut self, trader: Trader) -> bool {
        let at = self
            .world
            .camp_folk()
            .find(|(_, t)| *t == trader)
            .map(|(id, _)| self.world.structure(id).pos);
        let Some(at) = at.filter(|_| self.world.at_camp()) else {
            return false;
        };
        let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| at.offset(dx, dy))
            .find(|&p| {
                self.world.is_passable(p)
                    && self
                        .world
                        .actor_at(p)
                        .is_none_or(|id| id == ActorId::PLAYER)
            });
        let Some(free) = free else {
            return false;
        };
        self.world.player_mut().pos = free;
        self.world.refresh_sight();
        // A test deal can cross the whole camp without a walking animation.
        // Keep the trader in view when the script closes the list.
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.refresh_ui();
        true
    }

    /// The sheets the looter is drawn from, for the test scripts: the
    /// body, then each layer over it.
    #[func]
    fn dress_line(&self) -> GString {
        let (base, layers) = dress(&self.world);
        GString::from(format!("{base} {}", layers.join(" ")).trim())
    }

    /// Where a carried thing is shown at an open counter, on the page.
    #[func]
    fn trade_point(&self, name: GString) -> Vector2 {
        let name = name.to_string();
        let trade = self.trade.as_ref().filter(|_| self.trading().is_some());
        trade
            .and_then(|t| t.bind().point_of(&self.world, &name))
            .unwrap_or(Vector2::new(-1.0, -1.0))
    }

    /// The counter, for the test scripts: "" reads it; "open WHO" stands
    /// the looter by a trader and opens their counter; "buy LABEL" puts
    /// the first ware whose label holds it on the counter; "sell NAME"
    /// puts the first carried thing whose name holds it; "strike" strikes
    /// the deal; "list" goes to the trader's other dealings.
    #[func]
    fn trade_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        let (verb, rest) = what.split_once(' ').unwrap_or((what.as_str(), ""));
        match verb {
            "open" => {
                if let Some(trader) = qa_trader(rest).filter(|t| self.stand_by(*t)) {
                    self.open_trade(trader);
                }
            }
            "buy" => {
                if let Some(trader) = self.trading() {
                    let deal = self
                        .world
                        .wares(trader)
                        .iter()
                        .find(|w| w.offer.label.to_lowercase().contains(rest))
                        .map(|w| w.offer.deal);
                    if let (Some(deal), Some(trade)) = (deal, &mut self.trade) {
                        trade.bind_mut().put_buy(deal);
                    }
                }
            }
            "sell" => {
                let found = self.world.carried_items().into_iter().find(|i| {
                    self.world
                        .item(*i)
                        .display_name()
                        .to_lowercase()
                        .contains(rest)
                });
                if let (Some(id), Some(trade)) = (found, &mut self.trade) {
                    trade.bind_mut().put_sell(&self.world, id);
                }
            }
            "strike" => {
                self.strike_trade();
            }
            "list" => self.trade_key(Key::TAB, false),
            _ => {}
        }
        if let Some(trade) = &mut self.trade {
            trade.queue_redraw();
        }
        let open = self.trading();
        let (buys, sells) = self.trade.as_ref().map_or((Vec::new(), Vec::new()), |t| {
            let t = t.bind();
            (t.buys.clone(), t.sells.clone())
        });
        let r = open
            .map(|t| self.world.reckon(t, &buys, &sells))
            .unwrap_or_default();
        GString::from(
            format!(
                "open {} list {} buys {} sells {} buying {} selling {} net {} covered {} purse {}",
                open.map_or("none".to_string(), |t| format!("{t:?}").to_lowercase()),
                self.dealing().is_some(),
                buys.len(),
                sells.len(),
                r.buying,
                r.selling,
                r.net(),
                r.covered,
                self.world.purse()
            )
            .as_str(),
        )
    }

    /// The later rites and the witch's lessons, for the test scripts: ""
    /// reads them, the rest as `World::qa_later` has them.
    #[func]
    fn later_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            for event in self.world.qa_later(&what) {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.later_line().as_str())
    }

    /// Put a pair of torchbearers toward the edge of the fog for the
    /// chambers smoke test, independent of the night's wandering rolls.
    #[func]
    fn qa_mist_crew(&mut self) -> bool {
        let at = self.world.player().pos.offset(5, 2);
        if self.world.spawn_gang(at, 2).is_none() {
            return false;
        }
        self.world.refresh_sight();
        self.refresh_ui();
        true
    }

    /// Stage the departure or read the same leader's live position.
    #[func]
    fn qa_march(&mut self, start: bool) -> Vector2i {
        if start {
            for event in self.world.qa_march() {
                if let Event::Message(s) = event {
                    self.log(&s);
                }
            }
            self.world.refresh_sight();
            self.refresh_ui();
        }
        let Some((g, _)) = self.world.expedition_gangs().next() else {
            return Vector2i::new(-1, -1);
        };
        let p = self.world.actor(self.world.gangs()[g].leader).pos;
        Vector2i::new(p.x, p.y)
    }

    /// Visit an actual moor spawn for the weather and sprite checks.
    #[func]
    fn qa_bogwalkers(&mut self, visit: bool) -> i32 {
        let walkers: Vec<_> = self
            .world
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::Bogwalker)
            .map(|(_, a)| a.pos)
            .collect();
        if visit {
            for at in &walkers {
                for dir in Dir8::ALL {
                    let (dx, dy) = dir.delta();
                    let p = at.offset(3 * dx, 3 * dy);
                    if self.world.is_passable(p) && self.world.actor_at(p).is_none() {
                        self.world.player_mut().pos = p;
                        self.world.refresh_sight();
                        if self.world.is_visible(*at) {
                            self.refresh_ui();
                            return walkers.len() as i32;
                        }
                    }
                }
            }
            return -1;
        }
        walkers.len() as i32
    }

    /// The road and the sky, for the test scripts: "" reads them, the
    /// rest as `World::qa_road` has them.
    #[func]
    fn road_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            for event in self.world.qa_road(&what) {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.world.refresh_sight();
            self.refresh_ui();
        }
        GString::from(self.world.road_line().as_str())
    }

    /// Lays a tithe in the bowl of the tithe gate from what the looter
    /// carries, standing by it: for the test scripts.
    #[func]
    fn lay_tithe(&mut self) -> bool {
        let laid = self.world.lay_tithe();
        self.refresh_ui();
        laid
    }

    /// How the story stands, for the test scripts. "fence", "palisade",
    /// "door" and "down" as `World::qa_story` has them; a step that
    /// could not be taken says so.
    #[func]
    fn story_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        // "walk N": by the signpost, and down the trail to field N.
        if let Some(n) = what
            .strip_prefix("walk ")
            .and_then(|n| n.parse::<usize>().ok())
        {
            if !self.world.qa_story(&format!("signpost {n}")) {
                return GString::from(format!("could not {what}").as_str());
            }
            self.walk_to_field(n);
            let here = self.world.region().map(|r| r.here);
            if here != Some(n) {
                return GString::from(format!("could not {what}").as_str());
            }
        } else if !what.is_empty() && !self.world.qa_story(&what) {
            return GString::from(format!("could not {what}").as_str());
        }
        if !what.is_empty() {
            // The looter may have been set down far off: the camera goes
            // straight there.
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.story_line().as_str())
    }

    /// How the Sealkeepers stand, for the test scripts. "mouth" first
    /// stands the looter beside the open mouth of the nearest mound a
    /// stone could seal; "letter" has them read the next of her letters;
    /// "seal" sets a carried seal-stone and waits the work out.
    #[func]
    fn keepers_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if what == "seal" {
            let stone = self
                .world
                .carried_items()
                .into_iter()
                .find(|i| self.world.item(*i).kind == dungeon_core::ItemKind::SealStone);
            let Some(stone) = stone else {
                return GString::from("could not seal");
            };
            let mut events = self.world.perform(Action::UseItem(stone));
            let mut guard = 0;
            while self.world.task().is_some() && guard < 400 {
                events.extend(self.world.perform(Action::Continue));
                guard += 1;
            }
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.refresh_ui();
        } else if !what.is_empty() && !self.world.qa_keepers(&what) {
            return GString::from(format!("could not {what}").as_str());
        } else if !what.is_empty() {
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.keepers_line().as_str())
    }

    /// The threads of lore, for the test scripts. "Builders", "Goddess",
    /// "Wyrm" or "Letters" reads the next piece of that thread; "letter"
    /// puts one of her letters in the pack and breaks its seal; "wyrm"
    /// stands the Wyrm a few paces off and says its name to it, and
    /// "name" says it again to a Wyrm that stands. Answers
    /// with how the threads stand, or what could not be done.
    #[func]
    fn threads_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        let mut events = Vec::new();
        match what.as_str() {
            "" => {}
            "letter" => {
                let Some(letter) = self.world.qa_letter() else {
                    return GString::from("could not letter");
                };
                events = self.world.perform(Action::UseItem(letter));
            }
            "wyrm" | "name" => {
                let standing = self
                    .world
                    .actors()
                    .find(|(_, a)| a.alive && a.kind == ActorKind::LichDragon)
                    .map(|(id, _)| id);
                let wyrm = if what == "name" {
                    standing
                } else {
                    self.world.qa_wyrm()
                };
                let Some(wyrm) = wyrm else {
                    return GString::from(format!("could not {what}").as_str());
                };
                events = self.world.perform(Action::Interact(
                    dungeon_core::InteractionTarget::Actor(wyrm),
                    dungeon_core::Interaction::SpeakName,
                ));
            }
            other => {
                let Some(said) = self.world.qa_thread_said(other) else {
                    return GString::from(format!("could not {other}").as_str());
                };
                events = said;
            }
        }
        for event in events {
            if let Event::Message(text) = event {
                self.log(&text);
            }
        }
        self.refresh_ui();
        GString::from(self.world.threads_line().as_str())
    }

    /// The creature journal, for the test scripts: `route` fills the page
    /// of the creature `id` ("seen", "heard", "told", "fallen"); an empty
    /// route only answers how the pages stand.
    #[func]
    fn pages_line(&mut self, id: GString, route: GString) -> GString {
        let route = route.to_string();
        if !route.is_empty() {
            let Some(events) = self.world.qa_page(&id.to_string(), &route) else {
                return GString::from(format!("could not {route}").as_str());
            };
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.refresh_ui();
        }
        GString::from(self.world.pages_line().as_str())
    }

    /// How the spread of the dead stands in the field (13d), and which
    /// hands would come to the last fight: for the test scripts. "days N"
    /// moves the clock N days on into the second act first.
    #[func]
    fn spread_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if let Some(n) = what
            .strip_prefix("days ")
            .and_then(|n| n.parse::<u32>().ok())
        {
            for event in self.world.qa_spread_days(n) {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.refresh_ui();
        }
        GString::from(self.world.spread_line().as_str())
    }

    /// How the hand-made tombs of the field stand: for the test scripts.
    #[func]
    fn unique_line(&self) -> GString {
        GString::from(self.world.tomb_line().as_str())
    }

    /// Stands a ceiling prop beside the looter and puts a pickaxe in
    /// their pack: for the test scripts. `(-1, -1)` with no room.
    #[func]
    fn stand_prop(&mut self) -> Vector2i {
        let none = Vector2i::new(-1, -1);
        let Some(bag) = self.world.player_bag() else {
            return none;
        };
        self.world.spawn_item(
            dungeon_core::ItemKind::Pickaxe,
            dungeon_core::ItemLocation::Container(bag),
        );
        let Some(at) = self.world.stand_prop() else {
            return none;
        };
        self.world.refresh_sight();
        self.refresh_ui();
        Vector2i::new(at.x, at.y)
    }

    /// Puts a stick of chalk in the looter's pack: for the test scripts.
    #[func]
    fn hand_chalk(&mut self) -> bool {
        let Some(bag) = self.world.player_bag() else {
            return false;
        };
        self.world
            .spawn_item(
                dungeon_core::ItemKind::Chalk,
                dungeon_core::ItemLocation::Container(bag),
            )
            .is_some()
    }

    /// Sets the looter down beside the nearest gate of a kind ("door",
    /// "bricked_wall", "rubble", "portcullis", ...), or beside the pit
    /// in the moor for "pit", and gives that cell: for the test scripts.
    /// `(-1, -1)` when the field has none.
    #[func]
    fn stand_by_gate(&mut self, kind: GString) -> Vector2i {
        let none = Vector2i::new(-1, -1);
        let kind = kind.to_string();
        let here = self.world.player().pos;
        let at = if kind == "pit" {
            dungeon_core::validate::pits(&self.world)
                .first()
                .map(|(x, y)| GridPos::new(0, *x, *y))
        } else {
            self.world
                .gates()
                .iter()
                .filter(|g| g.kind.id() == kind)
                .min_by_key(|g| (g.at.x - here.x).abs().max((g.at.y - here.y).abs()))
                .map(|g| g.at)
        };
        let Some(at) = at else {
            return none;
        };
        self.stand_beside(at)
    }

    /// Sets the looter down by something of the roster: "mold", a kind
    /// that lies in wait or a creature, each by its data id. For the
    /// test scripts.
    #[func]
    fn stand_by_haunt(&mut self, what: GString) -> Vector2i {
        let what = what.to_string();
        let here = self.world.player().pos;
        // The nearest on the level the looter is on, before any other.
        let near = |p: &GridPos| {
            (
                p.level != here.level,
                (p.x - here.x).abs().max((p.y - here.y).abs()),
            )
        };
        let kind = ActorKind::from_id(&what);
        let at = if what == "mold" {
            self.world.molds().iter().copied().min_by_key(near)
        } else {
            self.world
                .lurks()
                .iter()
                .filter(|l| Some(l.kind) == kind)
                .map(|l| l.pos)
                .chain(
                    self.world
                        .actors()
                        .filter(|(_, a)| Some(a.kind) == kind && a.alive)
                        .map(|(_, a)| a.pos),
                )
                .min_by_key(near)
        };
        match at {
            Some(at) => self.stand_beside(at),
            None => Vector2i::new(-1, -1),
        }
    }

    /// Sets one of a kind two tiles from the looter, where the field in
    /// hand has none of its own. For the test scripts.
    #[func]
    fn raise_haunt(&mut self, what: GString) -> Vector2i {
        let none = Vector2i::new(-1, -1);
        let Some(kind) = ActorKind::from_id(&what.to_string()) else {
            return none;
        };
        let here = self.world.player().pos;
        let place = (-2..=2)
            .flat_map(|dy| (-2..=2).map(move |dx| (dx, dy)))
            .filter(|(dx, dy): &(i32, i32)| dx.abs().max(dy.abs()) == 2)
            .map(|(dx, dy)| here.offset(dx, dy))
            .find(|p| self.world.is_passable(*p) && self.world.actor_at(*p).is_none());
        let Some(place) = place else {
            return none;
        };
        if self.world.spawn_actor(kind, place).is_none() {
            return none;
        }
        self.world.refresh_sight();
        self.refresh_ui();
        Vector2i::new(place.x, place.y)
    }

    /// Does the first thing in reach whose menu label starts with
    /// `label`, as a click on the menu would. For the test scripts.
    #[func]
    fn do_in_reach(&mut self, label: GString) -> bool {
        let label = label.to_string();
        let here = self.world.player().pos;
        let found = Dir8::ALL
            .into_iter()
            .map(|d| here.offset(d.delta().0, d.delta().1))
            .chain([here])
            .flat_map(|p| self.world.interactions_at(p))
            .find(|(target, action)| match action {
                Interaction::Outdoors(work) => {
                    self.world.outdoor_label(*target, *work).starts_with(&label)
                }
                _ => action.label().starts_with(&label),
            });
        match found {
            Some((target, action)) => {
                self.qa_whole_walk = action == Interaction::Travel && !self.asks_which_field();
                self.perform(target, action);
                self.qa_whole_walk = false;
                true
            }
            None => false,
        }
    }

    /// Camp scripts can take the whole return trip in one action. The
    /// country and surroundings scripts exercise the actual map controls.
    #[func]
    fn qa_trail_home(&mut self) -> bool {
        if !self.world.on_first_cairns() {
            return false;
        }
        self.act(Action::TakeWay(0));
        self.world.at_camp()
    }

    /// The colour, the clouds and the rain over the open country, for the
    /// test scripts.
    #[func]
    fn sky_line(&self) -> GString {
        let sky = self.sky.as_ref().and_then(|s| s.line());
        GString::from(sky.unwrap_or("none".to_string()).as_str())
    }

    /// What is in the air over the open country and what is heard there,
    /// for the test scripts. "birds" sends some over at once.
    #[func]
    fn airs_line(&mut self, what: GString) -> GString {
        if what == "birds" {
            self.airs.hurry();
        }
        let bed = self.audio.bed().unwrap_or("none");
        GString::from(format!("{} bed {bed}", self.airs.line(self.anim_time)).as_str())
    }

    /// Stands the looter beside a small place of the open country, for the
    /// test scripts (`World::qa_spot`), and tells of all of them.
    #[func]
    fn spots_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            if !self.world.qa_spot(&what.to_string()) {
                return GString::from("no room");
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.spots_line().as_str())
    }

    /// In camp, with more than one field known, the scripts choose on the
    /// map like anyone else.
    fn asks_which_field(&self) -> bool {
        self.world.at_camp() && self.world.field_rows().len() > 1
    }

    /// Sets the looter's dread, for the test scripts, and says where it
    /// stands: dread, Nerve, state and turns of panic left.
    #[func]
    fn dread_line(&mut self, set: i32) -> GString {
        if set >= 0 {
            self.world.player_mut().dread = set;
            self.show_log();
        }
        GString::from(
            format!(
                "dread {} of {} {} panic {}",
                self.world.player().dread,
                self.world.nerve(),
                self.world.fear().name(),
                self.world.panicking()
            )
            .as_str(),
        )
    }

    /// The ghost that follows, for the test scripts. "piece" lays a
    /// torc that is wanted back at the looter's feet; "speak" has the
    /// ghost speak now and says what kind of thing it said; "back" sets
    /// the looter down at the tomb and lays the piece there. Anything
    /// else only asks. Gives "none", or its name, where it stands, how
    /// far from the looter, the looter's district and what was said.
    #[func]
    fn whisperer_line(&mut self, what: GString) -> GString {
        let mut said = "";
        use dungeon_core::voices::Era;
        match what.to_string().as_str() {
            "hesk" => self.world.practice_voice(Era::Hesk),
            "bronze" => self.world.practice_voice(Era::Bronze),
            "lost" => self.world.practice_voice(Era::Lost),
            "piece" => {
                let mut torc = dungeon_core::loot::Find::plain(dungeon_core::ItemKind::Torc);
                torc.notable = true;
                let here = self.world.player().pos;
                self.world.lay_wanted_piece(torc, here);
                self.refresh_ui();
            }
            "speak" => {
                let mut events = Vec::new();
                said = match self.world.whisper(&mut events) {
                    dungeon_core::Said::True => "true",
                    dungeon_core::Said::False => "false",
                    dungeon_core::Said::Other => "other",
                    dungeon_core::Said::Nothing => "nothing",
                };
                for event in events {
                    match event {
                        dungeon_core::Event::Whisper(text) => self.log_whisper(&text),
                        dungeon_core::Event::Message(text) => self.log(&text),
                        _ => {}
                    }
                }
            }
            "back" => {
                if let Some((item, tomb)) = self.world.whisperer().and_then(|h| h.piece) {
                    self.world.player_mut().pos = tomb;
                    self.world.refresh_sight();
                    self.act(Action::MoveItem(item, dungeon_core::ItemDest::Ground));
                }
            }
            _ => {}
        }
        let here = self.world.player().pos;
        let line = match self.world.whisperer() {
            None => format!("none zone {} {said}", self.world.zone_at(here)),
            Some(h) => format!(
                "{} at {},{} away {} zone {} seen {} {said}",
                h.name,
                h.pos.x,
                h.pos.y,
                h.pos.distance(here),
                self.world.zone_at(here),
                self.world.whisperer_in_view().is_some()
            ),
        };
        GString::from(line.as_str())
    }

    /// The gangs, for the test scripts. A mood ("wary", "greedy",
    /// "friendly", "hostile", "desperate") sets a gang of four down
    /// six tiles off in that mood; anything else only asks. Gives how
    /// many gangs the field has, and of the one nearest on this level
    /// its mood, standing, how many stand, how far its leader is from
    /// the looter and from its tomb, its haul, and the looter's name
    /// among the gangs and whether the talk is open.
    #[func]
    fn gang_line(&mut self, what: GString) -> GString {
        use dungeon_core::Mood;
        let what = what.to_string();
        let mood = match what.as_str() {
            "wary" => Some(Mood::Wary),
            "greedy" => Some(Mood::Greedy),
            "friendly" => Some(Mood::Friendly),
            "hostile" => Some(Mood::Hostile),
            "desperate" => Some(Mood::Desperate),
            _ => None,
        };
        let here = self.world.player().pos;
        if what == "aside" {
            // Out of the doorway: the looter changes places with the
            // one of the nearest gang who stands furthest from its tomb.
            let nearest = self
                .world
                .gangs()
                .iter()
                .enumerate()
                .filter(|(g, _)| !self.world.gang_alive(*g).is_empty())
                .min_by_key(|(_, gang)| self.world.actor(gang.leader).pos.distance(here))
                .map(|(g, gang)| (g, gang.goal));
            if let Some((g, Some(tomb))) = nearest {
                let at = self.world.structure(tomb).pos;
                let last = self
                    .world
                    .gang_alive(g)
                    .into_iter()
                    .max_by_key(|m| self.world.actor(*m).pos.distance(at));
                if let Some(last) = last {
                    self.world.change_places(last);
                    self.refresh_ui();
                }
            }
        }
        let here = self.world.player().pos;
        if let Some(mood) = mood {
            let spot = (3..=8)
                // In a small chamber the only free sight line can be
                // shorter. Keep the same visibility and occupancy checks.
                .chain([2, 1])
                .flat_map(|r: i32| {
                    (-r..=r)
                        .flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy)))
                        .filter(move |(dx, dy)| dx.abs().max(dy.abs()) == r)
                })
                .map(|(dx, dy)| here.offset(dx, dy))
                .find(|p| {
                    self.world.is_passable(*p)
                        && self.world.actor_at(*p).is_none()
                        && self.world.in_plain_view(here, *p)
                });
            if let Some(g) = spot.and_then(|at| self.world.spawn_gang(at, 4)) {
                self.world.set_gang_mood(g, mood);
            }
            self.world.refresh_sight();
            self.refresh_ui();
        }
        let nearest = self
            .world
            .gangs()
            .iter()
            .enumerate()
            .filter(|(g, gang)| {
                !self.world.gang_alive(*g).is_empty()
                    && self.world.actor(gang.leader).pos.level == here.level
            })
            .min_by_key(|(_, gang)| self.world.actor(gang.leader).pos.distance(here));
        let line = match nearest {
            None => format!(
                "gangs {} none here repute {}",
                self.world.gangs().len(),
                self.world.repute()
            ),
            Some((g, gang)) => {
                let lead = self.world.actor(gang.leader).pos;
                let to_tomb = gang
                    .goal
                    .map_or(-1, |t| self.world.structure(t).pos.distance(lead) as i32);
                format!(
                    "gangs {} mood {} standing {:?} alive {} away {} tomb {} haul {} repute {} talk {}",
                    self.world.gangs().len(),
                    gang.mood.map_or("unknown", |m| m.name()),
                    gang.standing,
                    self.world.gang_alive(g).len(),
                    lead.distance(here),
                    to_tomb,
                    gang.haul,
                    self.world.repute(),
                    self.parleying() || (self.dialogue_open() && self.world.parley().is_some())
                )
            }
        };
        GString::from(line.as_str())
    }

    /// Says the thing on the gang's list whose label begins with
    /// `label`, as Enter on that row would. For the test scripts.
    #[func]
    fn say_to_gang(&mut self, label: GString) -> bool {
        if self.dialogue_open() {
            let choice = self
                .dialogue
                .as_ref()
                .and_then(|d| d.bind().offer_index(&label.to_string()));
            if let Some(i) = choice {
                self.choose_reply(i);
                return true;
            }
            return false;
        }
        if !self.parleying() {
            return false;
        }
        let found = self
            .camp
            .as_mut()
            .is_some_and(|c| c.bind_mut().choose(&label.to_string()));
        if found {
            self.camp_deal_now();
        }
        found
    }

    /// Sets a cell of the cult ("cult greedy", "cult friendly", "cult
    /// wary", "cult hostile") or a scavenger ("scavenger") down in view
    /// of the looter, for the test scripts, and says how the nearest
    /// band that is not a looter gang stands: what it is, where its
    /// leader is, mood, standing, how many stand, how many know a rite,
    /// how many it has raised, its silver, what the cult makes of the
    /// looter, whether it holds something of theirs, and whether the
    /// talk is open.
    /// How things stand with the hired hands: for the test scripts.
    #[func]
    fn hired_line(&self) -> GString {
        let hire = self.world.hire();
        let here = self.world.player().pos;
        let mut line = format!(
            "hands {} out {} limit {} owed {} shunned {} list {}",
            hire.hands.len(),
            self.world.hands_out().len(),
            self.world.hire_limit(),
            hire.owed,
            hire.shunned,
            self.ordering
        );
        for hand in &hire.hands {
            let far = hand
                .actor
                .map(|a| self.world.actor(a).pos)
                .filter(|p| p.level == here.level)
                .map_or(-1, |p| p.distance(here) as i32);
            let carried = hand
                .pack
                .map_or(0, |p| self.world.container(p).items().len());
            line += &format!(
                " | {} {:?} {:?} {:?} far {far} trips {} carries {carried}",
                hand.name, hand.trade, hand.lot, hand.order, hand.trips
            );
        }
        GString::from(line.as_str())
    }

    #[func]
    fn portrait_line(&self) -> GString {
        GString::from(self.sister_portrait().unwrap_or_default())
    }

    /// The village for its scripted run, which can set the hour and the
    /// place first (`World::qa_village`), and go up to somebody.
    #[func]
    fn village_line(&mut self, what: GString) -> GString {
        if !what.is_empty() {
            for word in what.to_string().split(' ') {
                self.world.qa_village(word);
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        GString::from(self.world.village_line_qa().as_str())
    }

    /// The jobs of the village: `what` moves them on, as `World::qa_jobs`
    /// tells. For the test scripts.
    #[func]
    fn jobs_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_jobs(&what) else {
                return GString::from("refused");
            };
            self.qa_moved(events);
        }
        self.refresh_ui();
        GString::from(self.world.jobs_line().as_str())
    }

    /// The dead master of melee: `what` moves it on, as `World::qa_odrun`
    /// tells. For the test scripts.
    #[func]
    fn odrun_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let Some(events) = self.world.qa_odrun(&what) else {
                return GString::from("refused");
            };
            self.qa_moved(events);
        }
        self.refresh_ui();
        GString::from(self.world.odrun_line().as_str())
    }

    /// The people and the carts of the camp: `what` is as
    /// `World::qa_camp_life` tells. For the test scripts.
    #[func]
    fn camp_life_line(&mut self, what: GString) -> GString {
        let line = self.world.qa_camp_life(&what.to_string());
        self.qa_moved(Vec::new());
        self.refresh_ui();
        GString::from(line.as_str())
    }

    /// Stage a named crew and read the actual lead actor and agreement.
    #[func]
    fn crew_line(&mut self, what: GString) -> GString {
        let step = what.to_string();
        let (line, topic) = self.world.qa_crew(&step);
        if step == "return" {
            self.qa_moved(Vec::new());
            self.refresh_ui();
        }
        if let Some(t) = topic {
            self.open_dialogue(t, None);
        }
        GString::from(line.as_str())
    }

    /// The burglars out on the field: `what` is as `World::qa_wanderers`
    /// tells. For the test scripts.
    #[func]
    fn wanderers_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        let line = match what.as_str() {
            "rich" | "goods" => self.world.qa_field_goods(what == "rich"),
            _ => self.world.qa_wanderers(&what),
        };
        self.qa_moved(Vec::new());
        self.refresh_ui();
        GString::from(line.as_str())
    }

    /// The palisade: `what` moves it on, as `World::qa_palisade` tells.
    /// For the test scripts.
    #[func]
    fn palisade_line(&mut self, what: GString) -> GString {
        self.world.qa_palisade(&what.to_string());
        self.refresh_ui();
        let (n, all) = self.world.palisade();
        GString::from(format!("stakes {n} of {all} silver {}", self.world.funds()).as_str())
    }

    /// Goes up to somebody of the village and speaks to them.
    #[func]
    fn village_talk(&mut self, id: GString) -> bool {
        self.village_line(id.clone());
        let folk = self.world.villagers();
        let Some(v) = folk.into_iter().find(|v| id == v.id) else {
            return false;
        };
        self.perform(InteractionTarget::Walker(v.pos), Interaction::Talk);
        self.dialogue_open()
    }

    /// Street positions and the last reply from a buyer, for the market run.
    #[func]
    fn market_line(&self) -> GString {
        if let Some(trade) = self.trade.as_ref().filter(|ui| ui.is_visible()) {
            return GString::from(trade.bind().note.as_str());
        }
        let walkers = self.world.walkers();
        let line = walkers
            .iter()
            .map(|w| format!("{:?} {},{}", w.background, w.pos.x, w.pos.y))
            .collect::<Vec<_>>()
            .join(" ");
        GString::from(line.as_str())
    }

    /// What a visitor can see at the bar and under the open roofs.
    #[func]
    fn alehouse_line(&self) -> GString {
        use dungeon_core::ItemKind;
        let w = &self.world;
        let mut line = format!(
            "mood {} checks {}",
            w.mood(),
            w.player().character.mood_check()
        );
        for id in w.carried_items() {
            let item = w.item(id);
            if matches!(
                item.kind,
                ItemKind::WoodenMug | ItemKind::Waterskin | ItemKind::BeerSkin
            ) {
                line += &format!(" {:?} {}", item.kind, item.fuel);
            }
        }
        for person in w.walkers().into_iter().chain(w.camp_sleepers()) {
            if w.is_visible(person.pos) {
                line += &format!(" {:?} {},{}", person.activity, person.pos.x, person.pos.y);
            }
        }
        GString::from(line.as_str())
    }

    /// Read the actual status and character sheet after a scripted injury.
    #[func]
    fn clock_line(&mut self, strain: bool) -> GString {
        if strain && self.world.at_camp() {
            self.world.qa_camp_strain();
            self.refresh_ui();
        }
        let status = self.status_label.as_ref().unwrap().get_text();
        let sheet = self.sheet_layout().map_or(String::new(), |l| l.words());
        GString::from(format!("{status}\n{sheet}").as_str())
    }

    #[func]
    fn qa_dressed_wounds(&mut self) {
        self.world.qa_dressed_wounds();
        self.refresh_ui();
    }

    /// Test script checkpoints for the different roof and crowd states.
    #[func]
    fn camp_checkpoint(&mut self, x: i32, y: i32, silver: i32, days: i32, dusk: bool) -> GString {
        if !self.world.at_camp() {
            return GString::new();
        }
        let pos = GridPos::new(self.world.player().pos.level, x, y);
        if !self.world.is_passable(pos) {
            return GString::new();
        }
        self.world.player_mut().pos = pos;
        self.world
            .qa_camp_advance(silver.max(0) as u32, days.max(0) as u32, dusk);
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.refresh_ui();
        use dungeon_core::settlement::Site::*;
        [Inn, Smith, Healer, Shop, Lodge]
            .map(|s| self.world.construction(s).to_string())
            .join("")
            .as_str()
            .into()
    }

    /// For the test scripts: what the camp has told and how it takes to
    /// the looter, as one line. "rich" leaves a thousand silver with the
    /// fence; "old" walks the looter into the first old hand.
    #[func]
    fn rumour_line(&mut self, what: GString) -> GString {
        match what.to_string().as_str() {
            "rich" => self.world.qa_bank(10_000),
            "old" => {
                let at = self
                    .world
                    .structures()
                    .find(|(_, s)| s.kind == StructureKind::OldHand(0))
                    .map(|(_, s)| s.pos);
                if let Some(at) = at {
                    let beside = [(0, 1), (-1, 0), (1, 0), (0, -1)]
                        .into_iter()
                        .map(|(dx, dy)| at.offset(dx, dy))
                        .find(|p| self.world.is_passable(*p) && self.world.actor_at(*p).is_none());
                    if let Some(beside) = beside {
                        self.world.player_mut().pos = beside;
                        self.world.refresh_sight();
                        let dir = dungeon_core::geom::Dir8::ALL
                            .into_iter()
                            .find(|d| beside.offset(d.delta().0, d.delta().1) == at);
                        if let Some(dir) = dir {
                            self.act(Action::Move(dir));
                        }
                    }
                }
            }
            _ => {}
        }
        let stands = self
            .world
            .structures()
            .filter(|(_, s)| matches!(s.kind, StructureKind::OldHand(_)))
            .count();
        let esteem: Vec<String> = [Trader::Smith, Trader::Outfitter, Trader::Keeper]
            .into_iter()
            .map(|t| format!("{} {}", t.name(), self.world.esteem(t)))
            .collect();
        GString::from(
            format!(
                "{}; standing {}; dear {:?} cheap {:?}; old hands standing {}",
                self.world.rumour_line_of_state(),
                esteem.join(", "),
                self.world.camp().dear,
                self.world.camp().cheap,
                stands
            )
            .as_str(),
        )
    }

    /// For the test scripts: stands the looter by one of the camp's
    /// people and makes the deal on their list whose label begins so.
    #[func]
    fn deal_with(&mut self, who: GString, label: GString) -> bool {
        let Some(trader) = qa_trader(&who.to_string()) else {
            return false;
        };
        if !self.stand_by(trader) {
            return false;
        }
        self.open_camp(trader);
        let found = self
            .camp
            .as_mut()
            .is_some_and(|c| c.bind_mut().choose(&label.to_string()));
        if found {
            self.camp_deal_now();
        }
        found
    }

    /// Stands the looter by the hiring post and takes the row of its
    /// list whose label begins with `label`, as walking up and pressing
    /// Enter on it would. For the test scripts.
    #[func]
    fn deal_at_post(&mut self, label: GString) -> bool {
        let post = self
            .world
            .camp_folk()
            .find(|(_, t)| *t == Trader::Hiring)
            .map(|(id, _)| self.world.structure(id).pos);
        let Some(post) = post.filter(|_| self.world.at_camp()) else {
            return false;
        };
        let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| post.offset(dx, dy))
            .find(|&p| {
                self.world.is_passable(p)
                    && self
                        .world
                        .actor_at(p)
                        .is_none_or(|id| id == ActorId::PLAYER)
            });
        let Some(free) = free else {
            return false;
        };
        self.world.player_mut().pos = free;
        self.world.refresh_sight();
        self.open_camp(Trader::Hiring);
        let found = self
            .camp
            .as_mut()
            .is_some_and(|c| c.bind_mut().choose(&label.to_string()));
        if found {
            self.camp_deal_now();
        }
        self.refresh_ui();
        found
    }

    /// Gives the order whose row begins with `label`, as O and Enter on
    /// that row would. For the test scripts.
    #[func]
    fn order_hand(&mut self, label: GString) -> bool {
        self.open_orders();
        if !self.ordering {
            return false;
        }
        let label = label.to_string();
        let found = self.camp.as_mut().is_some_and(|c| {
            let mut ui = c.bind_mut();
            ui.choose_containing(&label)
        });
        if found {
            self.camp_deal_now();
        }
        found
    }

    #[func]
    fn band_line(&mut self, what: GString) -> GString {
        use dungeon_core::{Band, Mood};
        let what = what.to_string();
        let here = self.world.player().pos;
        // "scavenger?" and "cult?" only ask after the nearest of them.
        let only = match what.as_str() {
            "scavenger?" => Some(Band::Scavenger),
            "cult?" => Some(Band::Cult),
            _ => None,
        };
        let what = if only.is_some() { String::new() } else { what };
        if !what.is_empty() {
            let spot = (3..=8)
                .flat_map(|r: i32| {
                    (-r..=r)
                        .flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy)))
                        .filter(move |(dx, dy)| dx.abs().max(dy.abs()) == r)
                })
                .map(|(dx, dy)| here.offset(dx, dy))
                .find(|p| {
                    self.world.is_passable(*p)
                        && self.world.actor_at(*p).is_none()
                        && self.world.in_plain_view(here, *p)
                });
            if let Some(at) = spot {
                if what == "scavenger" {
                    self.world.spawn_scavenger(at);
                } else if let Some(g) = self.world.spawn_cult(at, 4) {
                    let mood = match what.trim_start_matches("cult ") {
                        "greedy" => Mood::Greedy,
                        "friendly" => Mood::Friendly,
                        "hostile" => Mood::Hostile,
                        _ => Mood::Wary,
                    };
                    self.world.set_gang_mood(g, mood);
                }
            }
            self.world.refresh_sight();
            self.refresh_ui();
        }
        // The band just set down, or else the nearest.
        let newest = (!what.is_empty()).then(|| self.world.gangs().len() - 1);
        let nearest = self
            .world
            .gangs()
            .iter()
            .enumerate()
            .filter(|(g, gang)| {
                gang.band != Band::Looters
                    && !self.world.gang_alive(*g).is_empty()
                    && self.world.actor(gang.leader).pos.level == here.level
                    && newest.is_none_or(|n| n == *g)
                    && only.is_none_or(|b| b == gang.band)
            })
            .min_by_key(|(_, gang)| self.world.actor(gang.leader).pos.distance(here));
        let line = match nearest {
            None => format!("band none cult {}", self.world.cult_standing()),
            Some((g, gang)) => {
                let lead = self.world.actor(gang.leader).pos;
                format!(
                    "band {:?} at {},{} mood {} standing {:?} alive {} adepts {} raised {} coin {} cult {} holds {} talk {}",
                    gang.band,
                    lead.x,
                    lead.y,
                    gang.mood.map_or("unknown", |m| m.name()),
                    gang.standing,
                    self.world.gang_alive(g).len(),
                    gang.adepts.len(),
                    gang.raised,
                    gang.haul,
                    self.world.cult_standing(),
                    gang.stolen.is_some(),
                    self.parleying()
                )
            }
        };
        GString::from(line.as_str())
    }

    /// Stage the shovel smoke run and inspect the real targeting, work
    /// and completion state without starting the action on the player's behalf.
    #[func]
    fn shovel_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if !what.is_empty() {
            let placed = match what.as_str() {
                "road" | "circle" => self.world.qa_antiquities(&what),
                _ => self.world.qa_shovel(&what),
            };
            if !placed {
                return GString::from("unavailable");
            }
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
            self.refresh_ui();
        }
        let here = self.world.player().pos;
        let task = self.world.task().map(|t| t.job);
        GString::from(
            format!(
                "ground {} side {} choosing {} task {task:?}",
                self.world.can_dig(here),
                self.world.can_dig(here.offset(0, 1)),
                self.choosing_dig,
            )
            .as_str(),
        )
    }

    /// Restocking, for the test scripts. With "post" the looter is set
    /// beside the gate or the trailhead of the field, whichever they
    /// are at. With "fill" every room counts as walked and the field is
    /// restocked on the spot. Says how restocking stands: times done,
    /// gangs still digging of all there have been, what they have taken
    /// and opened, mounds plundered, chalk marks, creatures standing.
    #[func]
    fn restock_line(&mut self, what: GString) -> GString {
        let what = what.to_string();
        if what == "post" {
            let level = if self.world.at_camp() {
                self.world.player().pos.level
            } else {
                0
            };
            let post = if level == 0 {
                self.world.trailhead()
            } else {
                self.world
                    .structures()
                    .find(|(_, s)| {
                        !s.gone && s.kind == StructureKind::Signpost && s.pos.level == level
                    })
                    .map(|(_, s)| s.pos)
            };
            let beside = post.and_then(|post| {
                Dir8::ALL
                    .into_iter()
                    .map(|d| post.offset(d.delta().0, d.delta().1))
                    .find(|p| self.world.is_passable(*p) && self.world.actor_at(*p).is_none())
            });
            let Some(beside) = beside else {
                return GString::from("no post");
            };
            self.world.player_mut().pos = beside;
            self.world.refresh_sight();
            self.refresh_ui();
        }
        let mut tally = String::new();
        if what == "fill" {
            self.world.walk_every_room();
            let (events, line) = self.world.restock_now();
            for event in events {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.world.refresh_sight();
            self.refresh_ui();
            tally = format!(" | {line}");
        }
        let rivals = self.world.rivals();
        let plundered = self
            .world
            .mounds()
            .iter()
            .filter(|(_, s)| *s == MoundState::Plundered)
            .count();
        GString::from(
            format!(
                "restocks {} gangs {} of {} haul {} opened {} plundered {} marks {} standing {}{tally}",
                self.world.restocks(),
                rivals.iter().filter(|r| !r.lost).count(),
                rivals.len(),
                rivals.iter().map(|r| r.haul).sum::<u32>(),
                rivals.iter().map(|r| r.opened).sum::<u32>(),
                plundered,
                self.world.marks().iter().filter(|m| m.chalk).count(),
                self.world.actors().filter(|(_, a)| a.alive).count() - 1,
            )
            .as_str(),
        )
    }

    /// The mouth of the nearest mound a gang of the camp has opened and
    /// chalked, for the test scripts. `(-1, -1)` when there is none.
    #[func]
    fn robbed_mound(&self) -> Vector2i {
        let here = self.world.player().pos;
        self.world
            .mounds()
            .iter()
            .filter(|(at, _)| self.world.marks().iter().any(|m| m.chalk && m.pos == *at))
            .min_by_key(|(at, _)| at.distance(here))
            .map_or(Vector2i::new(-1, -1), |(at, _)| Vector2i::new(at.x, at.y))
    }

    /// What the list of keys says, for the test scripts.
    #[func]
    fn keys_line(&self) -> GString {
        let words = self.keys_layout().map_or(String::new(), |l| l.words());
        GString::from(words.as_str())
    }

    /// The log as it is shown, markup and all, for the test scripts.
    #[func]
    fn log_markup(&self) -> GString {
        self.log_label
            .as_ref()
            .map(|l| l.get_text())
            .unwrap_or_default()
    }

    /// A button at the foot of the counter: the same as its key.
    #[func]
    fn trade_press(&mut self, key: i32) {
        use godot::obj::EngineEnum;
        if self.trading().is_some() {
            if let Some(key) = Key::try_from_ord(key) {
                self.trade_key(key, false);
            }
        }
    }

    /// Whether the looter has a flame in hand, for the test scripts.
    #[func]
    fn has_light(&self) -> bool {
        self.world.carried_light().is_some()
    }

    /// The looter's body and work, for the test scripts: "stamina X of
    /// Y task B pit B traps_found N trap_near X Y", the last the nearest
    /// trap on the level, found or not.
    #[func]
    fn body_line(&self) -> GString {
        let p = self.world.player();
        let here = self
            .world
            .traps()
            .iter()
            .filter(|t| t.pos.level == p.pos.level);
        let found = here.clone().filter(|t| t.found).count();
        let near = here
            .min_by_key(|t| t.pos.distance(p.pos))
            .map_or((-1, -1), |t| (t.pos.x, t.pos.y));
        GString::from(
            format!(
                "stamina {} of {} task {} pit {} traps_found {} trap_near {} {}",
                p.stamina,
                p.stamina_max(),
                self.world.task().is_some(),
                self.world.in_pit(),
                found,
                near.0,
                near.1
            )
            .as_str(),
        )
    }

    /// What stands open over the field, for the test scripts: "sheet",
    /// "pack", "help", "death", "ending" or "none".
    #[func]
    fn screen_line(&self) -> GString {
        let shown = |p: &Option<Gd<godot::classes::PanelContainer>>| {
            p.as_ref().is_some_and(|p| p.is_visible())
        };
        let name = if self.dialogue_open() {
            "dialogue"
        } else if shown(&self.sheet_panel) {
            "sheet"
        } else if self.inventory_visible() {
            "pack"
        } else if shown(&self.help_panel) {
            "help"
        } else if shown(&self.death_panel) {
            "death"
        } else if shown(&self.ending_panel) {
            "ending"
        } else if self.riting && self.camp.as_ref().is_some_and(|c| c.is_visible()) {
            "rites"
        } else {
            "none"
        };
        GString::from(name)
    }

    /// The nearest door on the looter's level, as "x y state stuck
    /// broken", or "none": for the test scripts.
    #[func]
    fn door_line(&self) -> GString {
        let here = self.world.player().pos;
        let door = self
            .world
            .structures()
            .map(|(_, s)| s)
            .filter(|s| s.kind == StructureKind::Door && s.pos.level == here.level)
            .min_by_key(|s| s.pos.distance(here));
        GString::from(
            match door {
                Some(d) => format!(
                    "{} {} {:?} {:?} {}",
                    d.pos.x, d.pos.y, d.state, d.stuck, d.broken
                ),
                None => "none".to_string(),
            }
            .as_str(),
        )
    }

    /// How many living creatures of a kind ("" for any) the looter can
    /// see: for the test scripts.
    #[func]
    fn in_view(&self, kind: GString) -> i32 {
        let kind = kind.to_string();
        self.world
            .actors()
            .skip(1)
            .filter(|(_, a)| a.alive && self.world.is_visible(a.pos))
            .filter(|(_, a)| kind.is_empty() || a.kind.name() == kind)
            .count() as i32
    }

    /// What ails the looter, for the test scripts.
    #[func]
    fn ailments_line(&self) -> GString {
        let h = &self.world.player().health;
        GString::from(
            format!(
                "poison {} numb {} paralysed {} spore {}",
                h.poison.is_some(),
                h.numb.len(),
                h.paralysed,
                h.spore_lung
            )
            .as_str(),
        )
    }

    /// The district the looter stands in and the middle of the `n`th
    /// district it is joined to (0 for its own): for the test scripts.
    #[func]
    fn district_line(&self, n: i32) -> GString {
        let here = self.world.player().pos;
        let Some(own) = self.world.district_at(here) else {
            return GString::from("no district");
        };
        let d = if n == 0 {
            own
        } else {
            match own.links.get(n as usize - 1) {
                Some(l) => &self.world.districts()[*l as usize],
                None => return GString::from("no district"),
            }
        };
        // The floor nearest the middle: the middle itself may be rock.
        let (mx, my) = (d.rect.0 + d.rect.2 / 2, d.rect.1 + d.rect.3 / 2);
        let level = &self.world.levels[here.level];
        let mut spot = (mx, my);
        let mut least = i32::MAX;
        for y in d.rect.1..d.rect.1 + d.rect.3 {
            for x in d.rect.0..d.rect.0 + d.rect.2 {
                let far = (x - mx).abs() + (y - my).abs();
                if far < least && level.tile(x, y).is_walkable() {
                    least = far;
                    spot = (x, y);
                }
            }
        }
        GString::from(
            format!(
                "{} {} {} tier {} rooms {} crypts {} | {}",
                spot.0,
                spot.1,
                d.theme().id,
                d.tier,
                d.rooms,
                d.side_crypts,
                d.name
            )
            .as_str(),
        )
    }

    /// How large the field is and what stands on it: for the test scripts.
    #[func]
    fn field_line(&self) -> GString {
        let level = self.world.current_level();
        GString::from(
            format!(
                "level {}x{} mounds {}",
                level.width,
                level.height,
                self.world.mounds().len()
            )
            .as_str(),
        )
    }

    /// What the looter has: for the test scripts.
    #[func]
    fn silver_line(&self) -> GString {
        let camp = self.world.camp();
        GString::from(
            format!(
                "purse {} banked {} visit {} camp {} dealing {}",
                self.world.purse(),
                camp.banked,
                camp.visit,
                self.world.at_camp(),
                self.dealing().is_some() || self.trading().is_some()
            )
            .as_str(),
        )
    }

    /// Exercise a long pile at the looter's feet and report the item
    /// that pack keys would act on. Used by the pack scenario.
    #[func]
    fn qa_pack(&mut self, pile: bool) -> GString {
        let here = self.world.player().pos;
        if pile {
            for _ in 0..13 {
                self.world.spawn_item(
                    dungeon_core::ItemKind::Axe,
                    dungeon_core::ItemLocation::Ground(here),
                );
            }
            self.world.spawn_item(
                dungeon_core::ItemKind::Shovel,
                dungeon_core::ItemLocation::Ground(here),
            );
            self.refresh_ui();
        }
        let item = self
            .inventory
            .as_ref()
            .and_then(|inv| inv.bind().pointed(&self.world, self.shown_storage()));
        let count = self
            .world
            .current_level()
            .cell(here.x, here.y)
            .map_or(0, |cell| cell.items.len());
        let name = item.map_or("none".to_string(), |id| {
            let item = self.world.item(id);
            // One vial is told from the next by what is in it.
            if item.kind.is_vessel() {
                item.display_name()
            } else {
                item.kind.name().to_string()
            }
        });
        GString::from(format!("{count} ground / {name}").as_str())
    }

    /// The load line drawn for the current mouse or keyboard selection.
    #[func]
    fn qa_pack_load(&self) -> GString {
        self.inventory.as_ref().map_or_else(GString::new, |inv| {
            GString::from(
                inv.bind()
                    .load_line(&self.world, self.shown_storage())
                    .as_str(),
            )
        })
    }

    /// Called after the inventory has released its borrow of the game.
    #[func]
    fn pack_button(&mut self, button: i32) {
        if !self.inventory_visible() || self.world.death().is_some() {
            return;
        }
        let Some(key) = Key::try_from_ord(button) else {
            return;
        };
        if key == Key::ESCAPE {
            self.set_inventory_visible(false);
        } else {
            self.pack_key(key, false);
        }
    }

    /// Scripted visits still enter through the normal Talk interaction.
    #[func]
    fn stand_by_trader(&mut self, who: GString) -> bool {
        qa_trader(&who.to_string()).is_some_and(|t| self.stand_by(t))
    }

    /// Center of a visible sentry's square for the summons smoke run.
    #[func]
    fn pavilion_pixel(&self, inside: bool) -> Vector2 {
        self.world
            .pavilion_guards()
            .into_iter()
            .find(|&(p, post)| post == inside && self.world.is_visible(p) && !self.world.covered(p))
            .map_or(Vector2::new(-1., -1.), |(p, _)| {
                Vector2::new(p.x as f32 + 0.5, p.y as f32 + 0.5) * TILE
            })
    }

    #[func]
    fn guard_pixel(&self) -> Vector2 {
        self.guard
            .pose(TILE)
            .map_or(Vector2::new(-1., -1.), |p| p.0)
    }

    #[func]
    fn guide_pixel(&self) -> Vector2 {
        self.approach
            .pose(TILE)
            .map_or(Vector2::new(-1., -1.), |p| p.0)
    }

    #[func]
    fn dialogue_line(&self) -> GString {
        let Some(ui) = self.dialogue.as_ref().filter(|d| d.is_visible()) else {
            return GString::new();
        };
        GString::from(ui.bind().summary().as_str())
    }

    /// The number of the reply that holds these words, or -1: for the
    /// test scripts.
    #[func]
    fn reply_index(&self, words: GString) -> i32 {
        self.dialogue
            .as_ref()
            .filter(|d| d.is_visible())
            .and_then(|d| d.bind().index_of(&words.to_string()))
            .unwrap_or(-1)
    }

    #[func]
    fn choose_reply(&mut self, index: i32) {
        use dungeon_core::burglars::Offer;
        use dungeon_core::dialogue::Next;
        let Some(ui) = self.dialogue.as_ref().filter(|d| d.is_visible()) else {
            return;
        };
        let Some(next) = ui.bind().choice(index) else {
            return;
        };
        match next {
            Next::Page(topic) => self.open_dialogue(topic, None),
            Next::Follow(line) => {
                if let Some(ui) = &mut self.dialogue {
                    ui.bind_mut().follow(line);
                }
            }
            Next::Unavailable => (),
            Next::Act(
                action @ (Action::BargainWith(_, Offer::Join(_) | Offer::JoinForShare(_))
                | Action::AnswerWalker(..)
                | Action::Travel(..)),
            ) => {
                self.close_dialogue();
                self.act(action);
            }
            Next::Act(action) => self.act(action),
            Next::Parley(offer) => {
                if offer.live {
                    self.close_dialogue();
                    self.act(Action::Parley(offer.approach));
                }
            }
            Next::Business(trader) => {
                self.close_dialogue();
                if self.world.trades_goods(trader) {
                    self.open_trade(trader);
                } else {
                    self.open_camp(trader);
                }
            }
            Next::Leave => self.close_dialogue(),
        }
    }

    /// Makes the deal selected in the camp list. Deferred from a click.
    #[func]
    pub(crate) fn camp_deal_now(&mut self) {
        let Some(chosen) = self.camp.as_mut().and_then(|c| c.bind_mut().chosen()) else {
            return;
        };
        if chosen.as_ref().is_ok_and(|a| self.start_aim(*a)) {
            return;
        }
        // The pack is looked into with the list out of the way, and a
        // rite is watched with it out of the way.
        if matches!(
            chosen,
            Ok(Action::Order(_, dungeon_core::Order::Carry)
                | Action::Rite(..)
                | Action::Ritual(
                    RitualAction::Prepare(..)
                        | RitualAction::Kindle
                        | RitualAction::Kit(dungeon_core::ritual_kit::KitAction::Salvage(_))
                )
                | Action::Spell(..)
                | Action::StudySpell(..)
                | Action::DismissArcane(_)
                | Action::Liquid(_)
                | Action::Undead(_)
                | Action::Study(_)
                | Action::AskScout
                | Action::Gather(_)
                | Action::Make(_)
                | Action::UseItem(_)
                | Action::Judge(_)
                | Action::ReadTestament(_)
                | Action::SetSnare(_)
                | Action::LaySalt
                | Action::Mend(_))
        ) {
            self.close_camp();
        }
        // A testament or a carving read turns a page.
        if matches!(
            chosen,
            Ok(Action::ReadTestament(_) | Action::Study(_) | Action::StudySpell(..))
        ) {
            self.audio.play("page_turn");
        }
        // Selling what is worn or in hand is asked for twice.
        if let Ok(Action::Deal(dungeon_core::Deal::Sell(_, item))) = chosen {
            let worn = matches!(
                self.world.item(item).location,
                dungeon_core::ItemLocation::Equipped(_)
            );
            if worn && self.sale_asked != Some(item) {
                self.sale_asked = Some(item);
                self.log(&format!(
                    "You have the {} on you. Choose it again to sell it.",
                    self.world.item(item).display_name()
                ));
                return;
            }
        }
        self.sale_asked = None;
        match chosen {
            Ok(action) => self.act(action),
            Err(why) if why.is_empty() => self.log("Not now."),
            Err(why) => self.log(&why),
        }
    }

    /// Who the looter is, when and where: for the test scripts.
    #[func]
    fn state_line(&self) -> GString {
        let p = self.world.player();
        GString::from(
            format!(
                "{} turn {} at {},{},{} playing {}",
                p.name,
                self.world.turn(),
                p.pos.level,
                p.pos.x,
                p.pos.y,
                self.playing
            )
            .as_str(),
        )
    }

    /// A line of the right-click window was chosen. Deferred from a click.
    #[func]
    fn context_pick(&mut self, index: i64) {
        let Some(mut menu) = self.context.clone().filter(|_| self.context_open()) else {
            return;
        };
        let item = menu.bind().item;
        let Some(pick) = menu.bind_mut().take(index as usize) else {
            return;
        };
        if self.world.death().is_some() {
            return;
        }
        match pick {
            Pick::Interact(target, action) => self.perform(target, action),
            Pick::Dig(at) => self.act(Action::Dig(at)),
            Pick::Country => self.back_to_country(),
            Pick::Act(action) if self.start_aim(action) => {}
            Pick::Act(action) => {
                if matches!(
                    action,
                    Action::ReadTestament(_) | Action::Study(_) | Action::StudySpell(..)
                ) {
                    self.audio.play("page_turn");
                }
                self.act(action);
            }
        }
        // The pack keeps the thing chosen for the keys and buttons.
        if self.inventory_visible() && item.is_some() {
            if let Some(mut pack) = self.inventory.clone() {
                pack.bind_mut().select(&self.world, item);
            }
        }
        self.refresh_ui();
    }

    /// The menu of a thing on the pack screen, its corner at `at`.
    #[func]
    pub(crate) fn pack_menu(&mut self, at: Vector2) {
        if !self.inventory_visible() || self.world.death().is_some() {
            return;
        }
        let storage = self.shown_storage();
        let item = self
            .inventory
            .as_ref()
            .and_then(|pack| pack.bind().pointed(&self.world, storage));
        match item {
            Some(item) => self.item_menu(item, storage, at),
            None => self.log("Point at a thing, or choose one with Tab, first."),
        }
    }

    /// The right-click window as text, or nothing when it is away: for
    /// the test scripts.
    #[func]
    fn context_line(&self) -> GString {
        self.context
            .as_ref()
            .filter(|_| self.context_open())
            .map_or_else(GString::new, |c| GString::from(c.bind().summary().as_str()))
    }

    /// Where to click for the first line that starts with a label.
    #[func]
    fn context_point(&self, label: GString) -> Vector2 {
        self.context
            .as_ref()
            .filter(|_| self.context_open())
            .and_then(|c| c.bind().point_of(&label.to_string()))
            .unwrap_or(Vector2::new(-1.0, -1.0))
    }
}

/// Parts what a menu line does from its odds and costs in brackets,
/// which go in the note. A bare chance stays on the line.
fn split_note(label: String) -> (String, String) {
    match label.strip_suffix(')').and_then(|l| l.split_once(" (")) {
        Some((what, note)) if note.len() > 5 => {
            let mut note = note.to_string();
            if let Some(first) = note.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            (what.to_string(), format!("{note}."))
        }
        _ => (label, String::new()),
    }
}

/// As many lines as the number keys can answer.
const MOST_CHOICES: usize = 9;

/// Where a neighbouring tile lies, in the words of the Use list.
fn side_name(dx: i32, dy: i32) -> &'static str {
    match (dx, dy) {
        (0, -1) => "to the north",
        (1, -1) => "to the north-east",
        (1, 0) => "to the east",
        (1, 1) => "to the south-east",
        (0, 1) => "to the south",
        (-1, 1) => "to the south-west",
        (-1, 0) => "to the west",
        (-1, -1) => "to the north-west",
        _ => "underfoot",
    }
}

/// Marks a log line as a ghost's, and the colour such a line is shown in.
const WHISPER_MARK: char = '\u{1}';
const WHISPER_COLOUR: &str = "8fd6c4";
/// Marks a log line as a hint for a new looter, shown in pale gold.
const HINT_MARK: char = '\u{2}';
const HINT_COLOUR: &str = "e8d48a";

impl Game {
    /// Sets the looter on a free tile beside `at` and brings the view.
    fn stand_beside(&mut self, at: GridPos) -> Vector2i {
        let Some(beside) = Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .find(|p| self.world.is_passable(*p) && self.world.actor_at(*p).is_none())
        else {
            return Vector2i::new(-1, -1);
        };
        self.world.player_mut().pos = beside;
        self.world.refresh_sight();
        self.refresh_ui();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        Vector2i::new(at.x, at.y)
    }
}

/// How a tile of ground is to be drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct GroundLook {
    tile: dungeon_core::Tile,
    door_closed: bool,
    /// The look of a mound's mouth, where this is one.
    mound: Option<u32>,
}

impl Game {
    /// Puts away what is open and lets the player choose a tile, for an
    /// action that needs one. False when this one does not.
    fn start_aim(&mut self, action: Action) -> bool {
        let aimed = match action {
            Action::Spell(s, ..) => s.def().range > 0,
            Action::Liquid(c) => c.needs_aim(),
            Action::Undead(c) => c.needs_aim(),
            Action::Potion(c) => c.needs_aim(),
            _ => false,
        };
        if aimed {
            self.close_camp();
            if self.inventory_visible() {
                self.set_inventory_visible(false);
            }
            let thrown = match action {
                Action::Potion(_) => true,
                Action::Liquid(c) => matches!(c, dungeon_core::liquids::LiquidAction::Throw(..)),
                _ => false,
            };
            self.aim = Some((action, self.world.player().pos, None));
            if thrown {
                self.log(&dungeon_core::potions::aim_line());
            } else {
                self.log(spells::line("target"));
            }
        }
        aimed
    }

    pub(crate) fn context_open(&self) -> bool {
        self.context.as_ref().is_some_and(|c| c.is_visible())
    }

    fn close_context(&mut self) {
        if let Some(menu) = &mut self.context {
            menu.bind_mut().put_away();
        }
    }

    fn item_menu(&mut self, item: dungeon_core::ItemId, beside: Option<ContainerId>, at: Vector2) {
        let lines = self
            .world
            .item_menu(item, beside)
            .into_iter()
            .map(Line::from)
            .collect();
        let it = self.world.item(item).clone();
        if let Some(menu) = &mut self.context {
            menu.bind_mut().show(
                crate::inventory_ui::capitalised(it.display_name()),
                Some((item, it)),
                lines,
                at,
            );
        }
    }

    /// Everything that can be done on a tile: what is there to eat,
    /// drink or fill first, then what hands can do, then digging.
    fn tile_menu(&mut self, pos: GridPos, dig: Option<&str>, at: Vector2) {
        let words = dungeon_core::menu::words();
        let mut lines: Vec<Line> = self
            .world
            .uses_at(pos)
            .into_iter()
            .map(Line::from)
            .collect();
        let hands = self.world.interactions_at(pos);
        let title = match hands
            .iter()
            .find(|(t, _)| !matches!(t, InteractionTarget::ItemsAt(_)))
        {
            Some((InteractionTarget::Item(i), _)) => self.world.item(*i).display_name(),
            Some((InteractionTarget::Actor(a), _)) => self.world.actor_name(*a).to_string(),
            Some((target, _)) => self.target_name(*target).to_string(),
            None if self.world.dog_at() == Some(pos) => dungeon_core::dog::words().name.clone(),
            None if pos == self.world.player().pos => words.yourself.clone(),
            None if self.world.beast_on(pos).is_some() => {
                let i = self.world.beast_on(pos).expect("asked just now");
                self.world.beast_name(i).to_string()
            }
            None if dig.is_some() => words.ground.clone(),
            None => words.water.clone(),
        };
        lines.extend(hands.into_iter().map(|(target, action)| {
            let (label, note) = split_note(self.menu_label(target, action));
            let note = self
                .world
                .ground_pickup_note(target, action)
                .unwrap_or(note);
            Line {
                label,
                note,
                live: true,
                pick: Pick::Interact(target, action),
            }
        }));
        lines.extend(dig.map(|label| {
            let (label, note) = split_note(label.to_owned());
            Line {
                label,
                note,
                live: true,
                pick: Pick::Dig(pos),
            }
        }));
        if pos == self.world.player().pos
            && (self.world.on_open_land(pos) || self.world.on_first_cairns())
        {
            lines.push(Line {
                label: dungeon_core::country::words().to_map.clone(),
                note: "<".into(),
                live: true,
                pick: Pick::Country,
            });
        }
        if lines.is_empty() {
            self.log(&words.nothing);
            return;
        }
        if let Some(menu) = &mut self.context {
            menu.bind_mut()
                .show(crate::inventory_ui::capitalised(title), None, lines, at);
        }
    }

    /// What the ground of a cell looks like to the looter.
    fn ground_look(&self, pos: GridPos, cell: &dungeon_core::Cell) -> GroundLook {
        let door_closed = cell.structures.iter().any(|s| {
            let st = self.world.structure(*s);
            st.kind == StructureKind::Door && st.blocks_movement()
        });
        // The way into a mound is drawn as the mound is found.
        let mouth = matches!(cell.tile, dungeon_core::Tile::Mound(piece) if piece == dungeon_core::tile::MOUND_ENTRANCE);
        let mound = mouth
            .then(|| self.world.mound_at(pos))
            .flatten()
            .map(|(state, opened)| match state {
                MoundState::Open => 0,
                MoundState::Sealed if opened => 0,
                MoundState::Sealed => 1,
                MoundState::Buried if opened => 5,
                MoundState::Buried => 2,
                MoundState::Plundered => 3,
                MoundState::Collapsed => 4,
            });
        let tile = crate::crypt::visible_tile(&self.world, cell);
        GroundLook {
            tile,
            door_closed,
            mound,
        }
    }

    /// The tiles of a chunk, clipped to the level.
    fn chunk_cells(&self, level: usize, cx: i32, cy: i32) -> (i32, i32, i32, i32) {
        let (w, h) = self
            .world
            .levels
            .get(level)
            .map_or((0, 0), |l| (l.width, l.height));
        (
            cx * chunk::SIDE,
            cy * chunk::SIDE,
            ((cx + 1) * chunk::SIDE).min(w),
            ((cy + 1) * chunk::SIDE).min(h),
        )
    }

    /// Draws the remembered ground of one chunk. Called by the chunk
    /// when the engine wants it drawn again.
    pub(crate) fn draw_ground(&self, canvas: &mut Gd<CanvasItem>, level: usize, cx: i32, cy: i32) {
        let Some(map) = self.world.levels.get(level) else {
            return;
        };
        let (x0, y0, x1, y1) = self.chunk_cells(level, cx, cy);
        let chunk = Rect2i::new(Vector2i::new(x0, y0), Vector2i::new(x1 - x0, y1 - y0));
        let crypt = self
            .world
            .is_crypt_level(level)
            .then(|| crate::crypt::Crypts::in_chunk(&self.world, level, chunk));
        let hills = if level == 0 {
            crate::art::Barrow::in_chunk(&self.world, chunk)
        } else {
            Vec::new()
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let Some(cell) = map.cell(x, y) else {
                    continue;
                };
                let pos = GridPos::new(level, x, y);
                // Unknown cells and solid rock stay black.
                if !self.world.is_remembered(pos) || cell.tile == dungeon_core::Tile::Void {
                    continue;
                }
                let at = Vector2::new(x as f32, y as f32) * TILE;
                if Some(level) == self.world.camp().level
                    && self.art.camp_ground(canvas, &self.world, pos, at)
                {
                    continue;
                }
                let look = self.ground_look(pos, cell);
                if matches!(
                    look.tile,
                    dungeon_core::Tile::Chasm | dungeon_core::Tile::Span { .. }
                ) {
                    crate::engines::chasm(&self.art, &self.world, canvas, pos, look.tile, at);
                    continue;
                }
                // Steps that were under the turf.
                if level == 0
                    && look.tile == dungeon_core::Tile::StairsDown
                    && self.art.tile(
                        canvas,
                        dungeon_core::Tile::Grass { variant: 0 },
                        false,
                        None,
                        at,
                    )
                    && crate::engines::steps(&self.art, canvas, at)
                {
                    continue;
                }
                if level == 0
                    && (matches!(
                        look.tile,
                        dungeon_core::Tile::Grass { .. }
                            | dungeon_core::Tile::Bog { .. }
                            | dungeon_core::Tile::Water { .. }
                            | dungeon_core::Tile::Mound(_)
                            | dungeon_core::Tile::Tree { .. }
                            | dungeon_core::Tile::Boards { .. }
                            | dungeon_core::Tile::Crag { .. }
                    ) || self.world.on_old_road(pos))
                    && self.art.field_tile(
                        canvas,
                        &hills,
                        &self.world,
                        Vector2i::new(x, y),
                        look.tile,
                        look.mound,
                        level,
                    )
                {
                    continue;
                }
                // A chamber drawn whole from one picture: its cell goes
                // over the tile wherever the tile is still what the
                // picture shows, stone for stone and floor for floor.
                let mut overlay = None;
                let picture = self.world.picture_at(pos);
                // Keep the original painted halls. The new first-level
                // octagons follow the same cut, including sloping walls.
                let hall = picture.is_some_and(|p| {
                    matches!(
                        p.art,
                        dungeon_core::picture::ChamberArt::Hall
                            | dungeon_core::picture::ChamberArt::HallOpen
                    )
                });
                if !hall
                    && crypt
                        .as_ref()
                        .is_some_and(|layer| layer.draw(&self.art, canvas, pos, look.tile, at))
                {
                    continue;
                }
                if let Some(part) = picture {
                    use dungeon_core::Tile;
                    let agrees = match look.tile {
                        Tile::Wall(_) => part.shows == '#',
                        Tile::EarthFloor | Tile::StoneFloor { .. } => part.shows == '.',
                        _ => false,
                    };
                    // Its stone stands on black; its floor is laid over
                    // the ground below.
                    if agrees && part.art.floorless() && part.shows == '.' {
                        overlay = Some(part);
                    } else if agrees
                        && self
                            .art
                            .chamber_cell(canvas, part.art.file(), part.column, part.row, at)
                    {
                        continue;
                    }
                }
                let drawn = match look.mound {
                    Some(mouth) => self.art.mound_entrance(canvas, mouth, at),
                    None => false,
                };
                let set = self
                    .world
                    .district_at(pos)
                    .map(|d| match d.theme().id.as_str() {
                        "ossuary_galleries" => "ossuary",
                        other => other,
                    });
                if level > 0
                    && crypt.is_none()
                    && !drawn
                    && crate::stonework::draw(
                        &self.art,
                        &self.world,
                        canvas,
                        pos,
                        (look.tile, look.door_closed),
                        set,
                        at,
                    )
                {
                    if let Some(part) = overlay {
                        self.art
                            .chamber_cell(canvas, part.art.file(), part.column, part.row, at);
                    }
                    continue;
                }
                if !drawn && !self.art.tile(canvas, look.tile, look.door_closed, set, at) {
                    paint::tile(canvas, look.tile, at);
                }
                if level > 0 && set.is_none() && overlay.is_none() {
                    if let dungeon_core::Tile::Wall(_) = look.tile {
                        let (open, wall) = self.walls_around(pos);
                        self.art.dress_wall(canvas, open, wall, at);
                    }
                }
                if level == 0 && !drawn {
                    self.shade_hill(canvas, pos, at);
                }
                if let Some(part) = overlay {
                    self.art
                        .chamber_cell(canvas, part.art.file(), part.column, part.row, at);
                }
            }
        }
        if level == 0 && self.world.hexagon().is_some() {
            self.draw_growth(canvas, map, chunk);
        }
        if Some(level) == self.world.camp().level {
            self.art.camp_growth(canvas, &self.world, chunk);
        }
    }

    /// The trees and the rock of the open country, each chunk its share of
    /// those that lean into it, and a shade over what lies past the edge.
    fn draw_growth(&self, canvas: &mut Gd<CanvasItem>, map: &dungeon_core::Level, chunk: Rect2i) {
        let within = Rect2::new(
            chunk.position.to_vector2() * TILE,
            chunk.size.to_vector2() * TILE,
        );
        self.art.round_corners(canvas, map, chunk, within, true);
        let village = self.world.village_ground();
        if village {
            for y in chunk.position.y..chunk.end().y {
                for x in chunk.position.x..chunk.end().x {
                    self.art.village_crop(canvas, x, y);
                }
            }
        }
        self.art.low_growth(canvas, &self.world, chunk);
        for y in chunk.position.y..chunk.end().y + 2 {
            for x in chunk.position.x - 2..=chunk.end().x {
                let at = Vector2i::new(x, y);
                self.art.growth(canvas, map, at, within, Color::WHITE);
                if village {
                    self.art.village_prop(canvas, x, y, within, Color::WHITE);
                }
            }
        }
        for y in chunk.position.y..chunk.end().y {
            for x in chunk.position.x..chunk.end().x {
                if self.world.past_the_edge(GridPos::new(0, x, y)) {
                    let at = Vector2::new(x as f32, y as f32) * TILE;
                    canvas.draw_rect(
                        Rect2::new(at, Vector2::splat(TILE)),
                        Color::from_rgba(0.03, 0.04, 0.05, 0.4),
                    );
                }
            }
        }
    }

    /// The dark over every tile in view of the open country and one more
    /// all round. What is out of sight there is known like the back of a
    /// map, and only dimmed.
    fn veil_over(&self, (x0, y0, x1, y1): (i32, i32, i32, i32), sky: u8) -> paint::Veil {
        let level = self.world.player().pos.level;
        // Never lighter than what is in view under the same sky.
        let unseen = 0.42 + f32::from(6 - sky.min(6)) * 0.045;
        let mut dark = Vec::new();
        for y in y0 - 1..=y1 {
            for x in x0 - 1..=x1 {
                let pos = GridPos::new(level, x, y);
                let brightness = self.world.sight().brightness(pos);
                dark.push(if !self.world.is_visible(pos) {
                    unseen
                } else {
                    f32::from(6 - brightness.min(6)) * 0.09
                });
            }
        }
        paint::Veil {
            corner: (x0 - 1, y0 - 1),
            across: x1 - x0 + 2,
            dark,
        }
    }

    /// A tree in view hides the ground behind it, which the dark of the
    /// unseen would otherwise cut its crown off with.
    fn draw_crowns(&self, canvas: &mut Gd<CanvasItem>, view: (i32, i32, i32, i32)) {
        let (x0, y0, x1, y1) = view;
        let level = self.world.current_level();
        for y in y0..(y1 + 2).min(level.height) {
            for x in x0..x1 {
                // The top of a rock is as wide as the rock, and lies in the
                // dark behind it like any other ground.
                let on = self.world.player().pos.level;
                if level.tile(x, y).growth().is_none()
                    || !self.world.is_visible(GridPos::new(on, x, y))
                {
                    continue;
                }
                let light = self.world.sight().brightness(GridPos::new(on, x, y));
                let tone = 1. - (6 - light.min(6)) as f32 * 0.09;
                for (dx, dy) in [(-1, -2), (0, -2), (1, -2), (-1, -1), (0, -1), (1, -1)] {
                    if self.world.is_visible(GridPos::new(on, x + dx, y + dy)) {
                        continue;
                    }
                    let cell = Vector2::new((x + dx) as f32, (y + dy) as f32) * TILE;
                    self.art.growth(
                        canvas,
                        level,
                        Vector2i::new(x, y),
                        Rect2::new(cell, Vector2::splat(TILE)),
                        Color::from_rgb(tone, tone, tone),
                    );
                }
            }
        }
    }

    /// Whoever stands behind a tree or a bush is seen through its leaves.
    pub(crate) fn draw_leaves_over(&self, canvas: &mut Gd<CanvasItem>, tile: GridPos, at: Vector2) {
        if self.world.village_ground() {
            let over = Rect2::new(at, Vector2::splat(TILE));
            self.art.village_front(canvas, tile, over);
        }
        self.landmark_over(canvas, tile, Rect2::new(at, Vector2::splat(TILE)));
        let level = self.world.current_level();
        for y in tile.y + 1..=tile.y + 2 {
            for x in tile.x - 1..=tile.x + 1 {
                self.art.growth(
                    canvas,
                    level,
                    Vector2i::new(x, y),
                    Rect2::new(at, Vector2::splat(TILE)),
                    Color::from_rgba(1., 1., 1., 0.6),
                );
            }
        }
    }

    /// Which of a cell's four neighbours, north, east, south and west, are
    /// open ground and which are walls, as far as the looter remembers.
    fn walls_around(&self, pos: GridPos) -> ([bool; 4], [bool; 4]) {
        let mut open = [false; 4];
        let mut wall = [false; 4];
        for (i, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
            let at = GridPos::new(pos.level, pos.x + dx, pos.y + dy);
            if !self.world.is_remembered(at) {
                continue;
            }
            let Some(cell) = self.world.levels[pos.level].cell(at.x, at.y) else {
                continue;
            };
            let tile = crate::crypt::visible_tile(&self.world, cell);
            open[i] = tile.is_walkable();
            wall[i] = matches!(tile, dungeon_core::Tile::Wall(_));
        }
        (open, wall)
    }

    /// Where the nearest cultist in sight stands at its rite, in pixels:
    /// the chant comes from there.
    fn chanting(&self) -> Option<Vector2> {
        let here = self.world.player().pos;
        self.world
            .actors()
            .filter(|(_, a)| {
                a.alive
                    && a.kind == ActorKind::TombCultist
                    && a.pos.level == here.level
                    && self.world.is_visible(a.pos)
            })
            .min_by_key(|(_, a)| a.pos.distance(here))
            .map(|(_, a)| {
                (Vector2::new(a.pos.x as f32, a.pos.y as f32) + Vector2::splat(0.5)) * TILE
            })
    }

    /// Fallback lighting for the old tile strip if the hill art is missing.
    fn shade_hill(&self, canvas: &mut Gd<CanvasItem>, pos: GridPos, at: Vector2) {
        if self.world.hill_height(pos) <= 0.0 {
            return;
        }
        let height = |x: i32, y: i32| self.world.hill_height(GridPos::new(pos.level, x, y));
        // How squarely a cell faces the light: rising toward the south
        // and east means its face is turned to the north-west.
        let lit = |x: i32, y: i32| {
            (height(x + 1, y) - height(x - 1, y)) + (height(x, y + 1) - height(x, y - 1))
        };
        // The crown catches the light and the foot lies in the dip
        // beside the ring of stone.
        let corner = |x: i32, y: i32| {
            let around = [(x - 1, y - 1), (x, y - 1), (x - 1, y), (x, y)];
            let slope = around.iter().map(|&(x, y)| lit(x, y)).sum::<f32>() / 4.0;
            let rise = around.iter().map(|&(x, y)| height(x, y)).sum::<f32>() / 4.0;
            let l = slope * 0.8 + (rise - 0.55) * 0.5;
            let a = (l.abs() * 1.1).min(0.45);
            if l >= 0.0 {
                Color::from_rgba(1.0, 0.96, 0.78, a)
            } else {
                Color::from_rgba(0.06, 0.05, 0.02, a)
            }
        };
        let (x, y) = (pos.x, pos.y);
        let points = PackedVector2Array::from(&[
            at,
            at + Vector2::new(TILE, 0.0),
            at + Vector2::new(TILE, TILE),
            at + Vector2::new(0.0, TILE),
        ]);
        let colours = PackedColorArray::from(&[
            corner(x, y),
            corner(x + 1, y),
            corner(x + 1, y + 1),
            corner(x, y + 1),
        ]);
        canvas.draw_polygon(&points, &colours);
    }

    /// A number that changes when the look of a chunk's ground does.
    fn ground_hash(&self, level: usize, cx: i32, cy: i32) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        let Some(map) = self.world.levels.get(level) else {
            return 0;
        };
        let (x0, y0, x1, y1) = self.chunk_cells(level, cx, cy);
        // Crypt bevels, and the corners of the ground, depend on the
        // remembered neighbour across a chunk edge.
        let margin = i32::from(
            level == 0 || self.world.is_crypt_level(level) || self.world.sunk_here().is_some(),
        );
        for y in (y0 - margin).max(0)..(y1 + margin).min(map.height) {
            for x in (x0 - margin).max(0)..(x1 + margin).min(map.width) {
                let pos = GridPos::new(level, x, y);
                match map.cell(x, y).filter(|_| self.world.is_remembered(pos)) {
                    Some(cell) => {
                        self.ground_look(pos, cell).hash(&mut hasher);
                        // What shows through it may fall in too.
                        if self.world.is_chasm(pos) || self.world.is_span(pos) {
                            let foot = self.world.floor_under(pos);
                            foot.map(|p| (p.level, self.world.levels[p.level].tile(p.x, p.y)))
                                .hash(&mut hasher);
                        }
                    }
                    None => 0u8.hash(&mut hasher),
                }
            }
        }
        hasher.finish()
    }

    /// The tiles the camera sees, with a margin: x0, y0, x1, y1.
    pub(crate) fn cells_in_view(&self) -> Option<(i32, i32, i32, i32)> {
        let camera = self.camera.as_ref()?;
        let half = self.base().get_viewport_rect().size / camera.get_zoom() / 2.0;
        let center = camera.get_screen_center_position();
        let level = self.world.current_level();
        Some((
            (((center.x - half.x) / TILE).floor() as i32 - 1).max(0),
            (((center.y - half.y) / TILE).floor() as i32 - 1).max(0),
            (((center.x + half.x) / TILE).ceil() as i32 + 1).min(level.width),
            (((center.y + half.y) / TILE).ceil() as i32 + 1).min(level.height),
        ))
    }

    /// Keeps a chunk of ground under everything the camera sees: makes
    /// those that are missing, has those drawn again whose tiles have
    /// changed, and lets go of those left far behind.
    fn tend_the_ground(&mut self) {
        let Some((x0, y0, x1, y1)) = self.cells_in_view() else {
            return;
        };
        let level = self.world.player().pos.level;
        let (c0, r0) = (x0.div_euclid(chunk::SIDE), y0.div_euclid(chunk::SIDE));
        let (c1, r1) = (
            (x1 - 1).max(x0).div_euclid(chunk::SIDE),
            (y1 - 1).max(y0).div_euclid(chunk::SIDE),
        );
        let stale = std::mem::take(&mut self.ground_stale);
        let center = self.player_pixel_center();
        if let (Some(mist), Some(camera)) = (&mut self.mist, &self.camera) {
            if stale {
                mist.update(&self.world, center);
            }
            mist.fit(camera);
        }
        if let (Some(sky), Some(camera)) = (&mut self.sky, &self.camera) {
            if stale {
                sky.update(&self.world);
            }
            sky.fit(camera);
        }
        if stale {
            let active = self.lighting.is_some();
            self.lighting = crate::lighting::Lighting::update(self.lighting.take(), &self.world);
            if active != self.lighting.is_some() {
                if let Some(node) = &mut self.shadows {
                    if let Some(material) = self.lighting.as_ref().and_then(|l| l.shadows.as_ref())
                    {
                        node.set_material(material);
                        node.show();
                    } else {
                        node.hide();
                        node.set_material(Gd::null_arg());
                    }
                }
                if let Some(lights) = &self.lighting {
                    let material = lights.material.clone();
                    self.base_mut().set_material(&material);
                } else {
                    self.base_mut().set_material(Gd::null_arg());
                }
            }
        }
        if let (Some(figure), Some(lights)) = (self.figure(ActorId::PLAYER), &mut self.lighting) {
            lights.follow_hand(&self.world, figure.right);
        }
        if let Some(node) = &mut self.shadows {
            if node.is_visible() {
                node.queue_redraw();
            }
        }
        for cy in r0..=r1 {
            for cx in c0..=c1 {
                let key = (level, cx, cy);
                if !stale && self.chunks.contains_key(&key) {
                    continue;
                }
                let hash = self.ground_hash(level, cx, cy);
                match self.chunks.get_mut(&key) {
                    Some((node, was)) => {
                        if *was != hash {
                            *was = hash;
                            node.queue_redraw();
                        }
                    }
                    None => {
                        let mut node = Chunk::new_alloc();
                        {
                            let mut chunk = node.bind_mut();
                            chunk.game = Some(self.to_gd());
                            chunk.level = level;
                            chunk.at = (cx, cy);
                        }
                        // Under what the game draws itself.
                        node.set_z_index(-2);
                        node.set_use_parent_material(true);
                        self.base_mut().add_child(&node);
                        self.chunks.insert(key, (node, hash));
                    }
                }
            }
        }
        // Those of other levels, or well out of view, are let go.
        let far = |k: &(usize, i32, i32)| {
            k.0 != level || k.1 < c0 - 3 || k.1 > c1 + 3 || k.2 < r0 - 3 || k.2 > r1 + 3
        };
        let gone: Vec<(usize, i32, i32)> = self.chunks.keys().filter(|k| far(k)).copied().collect();
        for key in gone {
            if let Some((mut node, _)) = self.chunks.remove(&key) {
                node.queue_free();
            }
        }
    }

    /// Forgets every drawn chunk: the world is another one.
    fn clear_the_ground(&mut self) {
        self.feedback = Feedback::default();
        self.looked_into.clear();
        for (_, (mut node, _)) in self.chunks.drain() {
            node.queue_free();
        }
        self.ground_stale = true;
    }

    /// The figure and its projected silhouette must follow the same frame
    /// of the action, even after the simulation has moved on.
    pub(crate) fn figure(&self, id: ActorId) -> Option<crate::feedback::Figure> {
        let actor = self.world.actor(id);
        let frame = (self.anim_time * 4.0) as u32 + id.0;
        let rest = if id == ActorId::PLAYER {
            if self.world.death().is_some() {
                Pose::Fallen
            } else {
                Pose::Idle
            }
        } else if actor.mind.state == State::Dormant {
            if actor.kind == ActorKind::StoneWarden {
                Pose::Idle
            } else {
                Pose::Fallen
            }
        } else if frame.is_multiple_of(2) {
            Pose::Idle
        } else {
            Pose::Shift
        };
        self.feedback.figure(id, &self.world, rest)
    }

    pub(crate) fn creature_sprite(
        &self,
        canvas: &mut Gd<CanvasItem>,
        id: ActorId,
        figure: &crate::feedback::Figure,
        at: Vector2,
    ) -> bool {
        let kind = self.world.actor(id).kind;
        if matches!(kind, ActorKind::RivalLooter | ActorKind::GangLeader) {
            if let Some(background) = self.world.crew_background(id) {
                let look = figure::named(&self.world, &self.world.actor(id).name, Some(background));
                if self.art.player(
                    canvas,
                    at,
                    figure.right,
                    (self.anim_time * 6.) as u32,
                    Some(&look),
                    figure.pose,
                ) {
                    return true;
                }
            }
        }
        if kind == ActorKind::RisenLooter {
            let slug = self
                .world
                .fallen_risen(id)
                .map(|f| figure::named(&self.world, &f.name, f.background));
            if self.art.risen_looter(
                canvas,
                at,
                figure.right,
                (self.anim_time * 6.0) as u32,
                slug.as_deref(),
                figure.pose == Pose::Strike,
            ) {
                return true;
            }
        }
        if kind == ActorKind::LichDragon {
            let actor = self.world.actor(id);
            let asleep = (actor.alive && actor.mind.state == State::Dormant)
                .then_some((self.anim_time * 0.6) as u32);
            let seen = |x: i32, up: i32| self.world.is_visible(figure.tile.offset(x, -up));
            return self
                .art
                .wyrm(canvas, figure.pose, asleep, at, figure.right, seen);
        }
        let look = match kind {
            // What each of these had on it is gone (`barrow_dead.rs`).
            ActorKind::CairnWalker | ActorKind::PyreDead | ActorKind::Oathman
                if self.world.stripped(id) =>
            {
                match kind {
                    ActorKind::CairnWalker => "cairn_walker_bare",
                    ActorKind::PyreDead => "pyre_dead_out",
                    _ => "oathman_bare",
                }
            }
            ActorKind::Torchbearer => "torchbearer",
            ActorKind::Porter => "porter",
            ActorKind::Digger => "digger",
            ActorKind::LoreReader => "lore_reader",
            ActorKind::ManAtArms if self.world.is_varashi(id) => "varashi",
            ActorKind::ManAtArms if self.world.is_vergevil(id) => "vergevil",
            ActorKind::ManAtArms if self.world.is_hild(id) => "smith",
            ActorKind::ManAtArms => "man_at_arms",
            ActorKind::Princess => self
                .world
                .depths()
                .map_or("princess", |d| crate::art::princess_look(&d.wyrm)),
            ActorKind::Deer if !self.world.is_stag(id) => "deer_hind",
            kind => kind.name(),
        };
        let mut pose = figure.pose;
        if kind.way().is_some() && pose != Pose::Fallen {
            if self.world.is_feeding(id) && pose != Pose::Strike {
                return self.art.feeding(canvas, look, at, figure.right);
            }
            // The third frame of an animal is one at a run.
            let state = self.world.actor(id).mind.state;
            if matches!(state, State::Fleeing | State::Hunting) {
                pose = Pose::Strike;
            }
        }
        self.art.creature(canvas, look, pose, at, figure.right)
    }

    fn draw_looter(
        &self,
        mut canvas: Gd<CanvasItem>,
        at: Vector2,
        facing_right: bool,
        pose: Pose,
        beat: u32,
    ) {
        let look = figure::of_player(&self.world);
        if self.world.seated() && self.world.death().is_none() {
            let sheet = format!("camp/seated_{look}");
            let seat = (beat / 3) % 2;
            if self
                .art
                .blit_sheet(&mut canvas, &sheet, seat, at, !facing_right)
            {
                return;
            }
        }
        let frame = (self.anim_time * 6.0) as u32;
        let (mut base, mut layers) = dress(&self.world);
        if self.feedback.magic.is_some() && pose == Pose::Strike {
            base = bare(&look);
            layers.retain(|layer| !layer.starts_with("held_"));
        }
        let sheets: Vec<&str> = std::iter::once(base.as_str())
            .chain(layers.iter().map(String::as_str))
            .collect();
        let art = &self.art;
        if !art.player_dressed(&mut canvas, at, facing_right, frame, &sheets, pose)
            && !art.player(&mut canvas, at, facing_right, frame, Some(&look), pose)
        {
            paint::player(&mut canvas, at, facing_right);
        }
    }

    /// How many chunks of ground are kept drawn: for the test scripts.
    pub(crate) fn chunks_kept(&self) -> usize {
        self.chunks.len()
    }

    fn player_pixel_center(&self) -> Vector2 {
        let p = self.world.necro_focus().unwrap_or(self.world.player().pos);
        (Vector2::new(p.x as f32, p.y as f32) + Vector2::splat(0.5)) * TILE
    }

    /// Where the save is kept.
    fn save_dir(&self) -> &std::path::Path {
        &self.save_dir
    }

    /// Saves a looter who is out and alive. The dead were saved when they
    /// died.
    fn save_now(&mut self) {
        if !self.playing || self.world.death().is_some() {
            return;
        }
        self.saved_turn = self.world.turn();
        if let Err(e) = dungeon_core::save::save(self.save_dir(), &self.world) {
            self.log(&e.to_string());
        }
        if let Some(replay) = &self.replay {
            let _ = dungeon_core::save::save_replay(self.save_dir(), replay);
        }
    }

    /// Puts the main menu up over whatever was going on.
    fn open_menu(&mut self, trouble: String) {
        self.save_now();
        self.close_camp();
        self.in_menu = true;
        self.playing = false;
        self.set_inventory_visible(false);
        if let Some(creation) = &mut self.creation {
            creation.set_visible(false);
        }
        if let Some(panel) = &mut self.death_panel {
            panel.set_visible(false);
        }
        let (saved, trouble) = match dungeon_core::save::peek(self.save_dir()) {
            Ok(header) => (Some(header), trouble),
            Err(dungeon_core::save::SaveError::Missing) => (None, trouble),
            Err(e) => (None, e.to_string()),
        };
        let bones = dungeon_core::save::bones(self.save_dir()).unwrap_or_default();
        if let Some(menu) = &mut self.main_menu {
            menu.bind_mut().open(saved, bones, trouble);
            menu.set_visible(true);
        }
    }

    fn menu_input(&mut self, event: Gd<InputEvent>) {
        let Ok(key) = event.try_cast::<InputEventKey>() else {
            return;
        };
        if key.is_pressed() {
            if let Some(menu) = &mut self.main_menu {
                menu.bind_mut().key(key.get_keycode(), key.is_echo());
            }
        }
    }

    pub(crate) fn cancel_creation(&mut self) {
        // A looter who thought of giving it up thinks better of it.
        if self.retiring {
            self.retiring = false;
            self.heir = false;
            self.playing = true;
            if let Some(creation) = &mut self.creation {
                creation.set_visible(false);
            }
            self.log("You think better of it. The barrows can have you a while longer.");
            return;
        }
        if !self.in_menu && !self.playing && self.making.is_none() {
            self.open_menu(String::new());
        }
    }

    /// An entry of the main menu was chosen. Returns what went wrong, if
    /// something did.
    pub(crate) fn menu_chosen(&mut self, entry: Entry) -> Option<String> {
        self.audio.play("ui_click");
        match entry {
            Entry::Continue => match dungeon_core::save::load(self.save_dir()) {
                Ok(world) => {
                    self.world = world;
                    if self.world.forgiving() && self.world.death().is_some() {
                        // The player quit at the report before pressing Enter.
                        self.begin_again();
                        return None;
                    }
                    self.clear_the_ground();
                    self.enter_play();
                    let name = self.world.player().name.clone();
                    self.log(&format!("{name} takes up where they left off."));
                    self.refresh_ui();
                    // Out on the map, what the next key means is what it meant
                    // when the looter stopped: the ground under their feet.
                    if self.world.abroad().is_some() {
                        if let Some(map) = &mut self.region_map {
                            map.bind_mut().choose_here();
                        }
                    }
                }
                Err(e) => return Some(e.to_string()),
            },
            Entry::NewLooter => {
                self.in_menu = false;
                if let Some(menu) = &mut self.main_menu {
                    menu.set_visible(false);
                }
                self.heir = false;
                // Where the last looter died, the next one follows them
                // into the same camp.
                let saved = dungeon_core::save::peek(self.save_dir()).ok();
                if saved.as_ref().is_some_and(|h| !h.can_continue()) {
                    if let Ok(world) = dungeon_core::save::load(self.save_dir()) {
                        self.world = world;
                        self.clear_the_ground();
                        self.seed = self
                            .seed
                            .wrapping_mul(6364136223846793005)
                            .wrapping_add(1442695040888963407);
                        self.make_heir();
                        self.refresh_ui();
                        return None;
                    }
                }
                self.world = World::new_demo(self.seed);
                self.clear_the_ground();
                if let Some(mut creation) = self.creation.clone() {
                    let replaces = saved.is_some_and(|h| h.can_continue());
                    creation.bind_mut().start(self.seed, replaces);
                    creation.set_visible(true);
                }
                self.refresh_ui();
            }
            Entry::Quit => {
                self.base().get_tree().quit();
            }
            Entry::Options => self.open_options(),
            Entry::Fallen | Entry::Prologue => {}
        }
        None
    }

    fn options_open(&self) -> bool {
        self.options.as_ref().is_some_and(|o| o.is_visible())
    }

    fn open_options(&mut self) {
        let settings = self.settings.clone();
        if let Some(options) = &mut self.options {
            options.bind_mut().open(settings);
        }
    }

    fn close_options(&mut self) {
        self.settings.save();
        if let Some(options) = &mut self.options {
            options.set_visible(false);
        }
    }

    fn options_input(&mut self, event: Gd<InputEvent>) {
        let Ok(key) = event.try_cast::<InputEventKey>() else {
            return;
        };
        if !key.is_pressed() {
            return;
        }
        let Some(mut options) = self.options.clone() else {
            return;
        };
        let outcome = options.bind_mut().key(key.get_keycode(), key.is_echo());
        if outcome == Outcome::Close {
            self.close_options();
        }
    }

    /// The options screen changed something: it takes effect at once.
    pub(crate) fn settings_changed(&mut self, settings: Settings) {
        self.audio.play("ui_click");
        self.settings = settings;
        self.apply_settings();
    }

    /// Sets the window, the sound, the text size and the colours.
    fn apply_settings(&mut self) {
        self.settings.apply(&self.base_db);
        if crate::art::set_old_art(self.settings.old_art) {
            if let Some(menu) = &mut self.main_menu {
                menu.queue_redraw();
            }
        }
        let size = self.settings.font_size();
        if let Some(theme) = &mut self.theme {
            theme.set_default_font_size(size);
        }
        let contrast = self.settings.contrast;
        if let Some(log) = &mut self.log_label {
            log.add_theme_constant_override("outline_size", if contrast { 10 } else { 6 });
            log.add_theme_color_override(
                "default_color",
                if contrast {
                    Color::WHITE
                } else {
                    Color::from_rgba8(251, 236, 205, 255)
                },
            );
        }
        if let Some(status) = &mut self.status_label {
            status.add_theme_constant_override("outline_size", if contrast { 8 } else { 0 });
            status.add_theme_color_override("font_outline_color", Color::BLACK);
        }
        self.show_log();
    }

    /// The colour of what the dead say in the log; brighter with high
    /// contrast, and always unlike the rest of the log.
    fn whisper_colour(&self) -> &'static str {
        if self.settings.contrast {
            "7ffff0"
        } else {
            WHISPER_COLOUR
        }
    }

    /// The key the game reads for a key pressed in play, as the player
    /// bound them. `None` for a default key that was given away.
    fn play_key(&self, key: Key) -> Option<Key> {
        let read = self.settings.translate(key);
        if self.inventory_visible() || !(self.choices.is_empty() && self.choice_groups.is_empty()) {
            // The pack and the Use list read their own keys; only the
            // key that shuts the pack is the player's.
            return if read == Some(Key::I) {
                read
            } else {
                Some(key)
            };
        }
        read
    }

    /// Hides the menus and hands the keys to the looter.
    fn enter_play(&mut self) {
        self.qa_old_rites = false;
        self.choosing_dig = false;
        self.aim = None;
        self.close_context();
        self.feedback = Feedback::default();
        // The ghosts of the place know who died here before.
        let dead = dungeon_core::save::bones(self.save_dir())
            .unwrap_or_default()
            .into_iter()
            // Those a forgiving world sent home are not among the dead.
            .filter(|b| !b.cause.ends_with(dungeon_core::save::SPARED))
            .map(|b| (b.name, b.cause))
            .collect();
        self.world.remember_the_dead(dead);
        self.in_menu = false;
        self.playing = true;
        if let Some(states) = &mut self.states {
            states.bind_mut().close_list();
        }
        self.target = None;
        self.sneaking = false;
        self.running = false;
        self.open_storage = None;
        self.messages.clear();
        self.saved_turn = self.world.turn();
        self.replay = cfg!(debug_assertions).then(|| dungeon_core::save::Replay::new(&self.world));
        if let Some(menu) = &mut self.main_menu {
            menu.set_visible(false);
        }
        if let Some(creation) = &mut self.creation {
            creation.set_visible(false);
        }
        self.approach = Default::default();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        if let Some(topic) = self.world.silver_question() {
            self.open_dialogue(topic, None);
        }
        // One who was out in the country when they left is there still.
        self.close_region();
        self.refresh_country();
    }

    /// Keys on the creation screen: up and down pick a background, Enter
    /// begins. The mouse is handled by the screen itself.
    fn creation_input(&mut self, event: Gd<InputEvent>) {
        let Ok(key) = event.try_cast::<InputEventKey>() else {
            return;
        };
        if !key.is_pressed() {
            return;
        }
        let Some(mut creation) = self.creation.clone() else {
            return;
        };
        match key.get_keycode() {
            Key::ESCAPE if !key.is_echo() => self.cancel_creation(),
            Key::UP | Key::KP_8 => creation.bind_mut().cycle(-1),
            Key::DOWN | Key::KP_2 => creation.bind_mut().cycle(1),
            Key::ENTER | Key::KP_ENTER if !key.is_echo() => {
                // Begin calls back into this node, so let go of it first.
                creation.call_deferred("begin_now", &[]);
            }
            _ => {}
        }
    }

    /// Starts the expedition with the looter that was just created.
    pub(crate) fn begin(
        &mut self,
        name: &str,
        character: Character,
        background: Option<Background>,
    ) {
        // The scripted runs keep the small practice field, where every
        // step is known; a game is played on a field of its own, which
        // takes long enough to make that it is made on another thread.
        if self.heir {
            self.heir = false;
            if std::mem::take(&mut self.retiring) {
                self.take_over(name, character, background);
            } else {
                self.succeed(name, character, background);
            }
            return;
        }
        if self.field_start || self.practice {
            let world = World::new_practice(self.seed, name, character, background);
            self.arrive(world, name, background);
            return;
        }
        let lone = self.lone;
        let stage = std::sync::Arc::new(std::sync::Mutex::new("Setting out"));
        let told = stage.clone();
        let (seed, who, sheet) = (self.seed, name.to_string(), character.clone());
        let params = dungeon_core::FieldParams {
            ring: self.ring.clone(),
            profile: self.profile.clone(),
            ..dungeon_core::FieldParams::default()
        };
        let handle = std::thread::spawn(move || {
            let mut watch = |now: &'static str| {
                if let Ok(mut stage) = told.lock() {
                    *stage = now;
                }
            };
            if lone {
                World::new_game_in(seed, &who, sheet, background, &params, &mut watch)
            } else {
                World::new_region_game(seed, &who, sheet, background, &mut watch)
            }
        });
        self.making = Some(Making {
            handle,
            stage,
            name: name.to_string(),
            character,
            background,
        });
        self.watch_the_making();
    }

    /// Shows how far the field has come and, once it is made, puts the
    /// looter in it.
    fn watch_the_making(&mut self) {
        let Some(making) = &self.making else {
            return;
        };
        if !making.handle.is_finished() {
            let stage = making.stage.lock().map_or("Setting out", |s| *s);
            if let Some(menu) = &mut self.main_menu {
                menu.bind_mut().trail(&making.name, stage);
            }
            return;
        }
        let Some(making) = self.making.take() else {
            return;
        };
        let world = making.handle.join().unwrap_or_else(|_| {
            // The thread died of something. Made here it either works
            // or says what is wrong where it can be seen.
            godot_error!("the field could not be made on its own thread; making it again");
            if self.lone {
                World::new_game(
                    self.seed,
                    &making.name,
                    making.character.clone(),
                    making.background,
                )
            } else {
                World::new_region_game(
                    self.seed,
                    &making.name,
                    making.character.clone(),
                    making.background,
                    &mut |_| {},
                )
            }
        });
        self.arrive(world, &making.name, making.background);
    }

    /// The next looter takes the place of one who died: same camp, same
    /// fields, and the body where it fell.
    fn succeed(&mut self, name: &str, character: Character, background: Option<Background>) {
        let events = self.world.next_looter(name, character, background);
        self.wear_the_look();
        self.settle_home();
        self.clear_the_ground();
        self.enter_play();
        self.save_now();
        let what = background.map_or("looter".to_string(), |b| b.name().to_lowercase());
        let silver = background.unwrap_or(Background::Thief).silver();
        self.log(&format!(
            "{name}, {what}, wakes in the looters' camp at dawn with {silver} silver, in a bed that was someone else's."
        ));
        for event in events {
            if let Event::Message(text) = event {
                self.log(&text);
            }
        }
        self.refresh_ui();
    }

    /// The looter in hand gives the barrows up: the creation screen
    /// opens for whoever takes the tent, and Escape there leaves things
    /// as they were.
    fn make_heir_of_living(&mut self) {
        if self.world.cannot_retire().is_some() {
            return;
        }
        self.retiring = true;
        self.close_camp();
        self.close_map();
        self.close_region();
        self.playing = false;
        self.sneaking = false;
        self.running = false;
        self.target = None;
        // Another face, another name, whoever it turns out to be.
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.make_heir();
    }

    /// The new looter takes the tent of one who retired.
    fn take_over(&mut self, name: &str, character: Character, background: Option<Background>) {
        let events = self.world.retire(name, character, background);
        self.wear_the_look();
        self.clear_the_ground();
        self.enter_play();
        self.save_now();
        let what = background.map_or("looter".to_string(), |b| b.name().to_lowercase());
        let silver = background.unwrap_or(Background::Thief).silver();
        self.log(&format!(
            "{name}, {what}, wakes in the looters' camp at dawn with {silver} silver, in a tent that was someone else's."
        ));
        for event in events {
            if let Event::Message(text) = event {
                self.log(&text);
            }
        }
        self.refresh_ui();
    }

    /// Opens the creation screen for the looter who follows the dead
    /// one of the world in hand.
    fn make_heir(&mut self) {
        self.heir = true;
        let dead = self.world.player().name.clone();
        let budget = self.world.heir_points();
        if let Some(mut creation) = self.creation.clone() {
            creation.bind_mut().start(self.seed, false);
            creation.bind_mut().follow(&dead, budget);
            creation.set_visible(true);
        }
    }

    fn wear_the_look(&mut self) {
        if let Some(look) = self.chosen_look.take() {
            self.world.set_look(look);
        }
    }

    /// Puts a new looter into their world and hands over the keys.
    fn arrive(&mut self, world: World, name: &str, background: Option<Background>) {
        self.world = world;
        self.world
            .set_forgiving(std::mem::take(&mut self.forgiving_start));
        self.wear_the_look();
        // The fields of whoever was here before go with their save.
        let _ = dungeon_core::save::forget(self.save_dir());
        self.clear_the_ground();
        let what = background.map_or("looter".to_string(), |b| b.name().to_lowercase());
        if self.field_start {
            self.enter_play();
            self.save_now();
            self.log(&format!(
                "{name}, {what}, stands among the barrows at dawn."
            ));
        } else {
            // Those who made their own looter come with a thief's purse.
            let silver = background.unwrap_or(Background::Thief).silver();
            self.world.start_at_camp(silver);
            self.enter_play();
            self.save_now();
            if self.world.region().is_some() {
                self.log(&dungeon_core::cart::arrival_log(name, &what, silver));
            } else {
                self.log(&format!(
                    "{name}, {what}, wakes in the looters' camp at dawn with {silver} silver."
                ));
            }
            if self.settings.hints {
                self.log("Leave through the south flap. Follow the road north for the red alehouse or south for the trail. Click a tent to walk inside.");
            }
        }
        self.log("Nothing here moves unless you do. Move with the numpad or arrow keys.");
        self.refresh_ui();
        // Only a newly created regional looter rides in. The arrival save
        // is already safe, so continuing goes directly to the camp.
        if let Some(topic) = self.world.first_cart() {
            self.open_dialogue(topic, None);
        }
    }

    /// An empty written page inside a panel.
    fn page_in<P: godot::obj::Inherits<Node>>(&self, panel: &mut Gd<P>) -> Gd<PageUi> {
        let mut page = PageUi::new_alloc();
        page.bind_mut().game = Some(self.to_gd());
        page.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
        page.set_mouse_filter(godot::classes::control::MouseFilter::IGNORE);
        panel.clone().upcast::<Node>().add_child(&page);
        page
    }

    fn sheet_layout(&self) -> Option<pages::Layout> {
        pages::sheet(&self.world, self.theme.as_ref()?, self.settings.font_size())
    }

    /// Writes the character sheet afresh, if it is up.
    fn refresh_sheet(&mut self) {
        if self.sheet_left().is_none() {
            return;
        }
        let layout = self.sheet_layout();
        if let Some(page) = &mut self.sheet_page {
            page.bind_mut().show_page(layout);
        }
        // Back to the size of its page: a panel grows by itself, but it
        // does not shrink.
        if let Some(panel) = &mut self.sheet_panel {
            panel.reset_size();
        }
    }

    fn toggle_sheet(&mut self) {
        if let Some(sheet) = &mut self.sheet_panel {
            let show = !sheet.is_visible();
            sheet.set_visible(show);
        }
        self.refresh_sheet();
    }

    /// The list of keys, with the keys as they are bound now.
    fn keys_layout(&self) -> Option<pages::Layout> {
        let theme = self.theme.as_ref()?;
        pages::keys(theme, self.settings.font_size(), |words| {
            let words = words
                .replace("{steps}", &self.step_keys())
                .replace("{magic}", spells::line("ritual_ui_help"));
            self.name_keys(&words)
        })
    }

    fn show_keys(&mut self) {
        let layout = self.keys_layout();
        if let Some(page) = &mut self.help_page {
            page.bind_mut().show_page(layout);
        }
        if let Some(help) = &mut self.help_panel {
            help.reset_size();
            help.set_visible(true);
        }
    }

    /// The keys that step: as a set, or by name once one is changed.
    fn step_keys(&self) -> String {
        let bound = |n: usize| self.settings.keys[n];
        if (0..4).all(|n| bound(n) == crate::settings::BINDINGS[n].1) {
            return dungeon_core::hints::words().steps.clone();
        }
        let names: Vec<String> = (0..4)
            .map(|n| crate::settings::key_name(bound(n)))
            .collect();
        names.join(", ")
    }

    /// Whether a window is up that has everything on it: the bars, the log
    /// and the line of place and time make room.
    pub(crate) fn wide_window(&self) -> bool {
        let shown = |p: &Option<Gd<godot::classes::PanelContainer>>| {
            p.as_ref().is_some_and(|p| p.is_visible())
        };
        self.trade.as_ref().is_some_and(|t| t.is_visible())
            || self
                .camp
                .as_ref()
                .is_some_and(|c| c.is_visible() && c.bind().wide())
            || shown(&self.ending_panel)
            || shown(&self.help_panel)
    }

    /// The ground the log's lines cover, while they are on show.
    pub(crate) fn log_area(&self) -> Option<Rect2> {
        let label = self.log_label.as_ref().filter(|l| l.is_visible())?;
        let high = label.get_content_height() as f32;
        if self.log_reach <= 0.0 || high <= 0.0 {
            return None;
        }
        let end = label.get_position().y + label.get_size().y;
        Some(Rect2::new(
            Vector2::new(0.0, end - high - 6.0),
            Vector2::new(label.get_position().x + self.log_reach + 8.0, high + 12.0),
        ))
    }

    pub(crate) fn log(&mut self, text: &str) {
        // Food eaten when nothing is wanting gives nothing back.
        let text = self.name_keys(text).replace(" (0 stamina)", "");
        if let Some(map) = self.region_map.as_mut().filter(|m| m.is_visible()) {
            map.bind_mut().note(&text);
        }
        // A line begins with a capital, also when it opens with a name such
        // as "the old diggers". The marks before it stay as they are.
        let words = text.trim_start_matches([WHISPER_MARK, HINT_MARK]);
        let marks = &text[..text.len() - words.len()];
        self.messages
            .push(format!("{marks}{}", crate::front::capitalised(words)));
        let start = self.messages.len().saturating_sub(LOG_LINES);
        self.messages.drain(..start);
        self.show_log();
    }

    /// A word for a new looter, when hints are on, in the hint colour.
    fn log_hint(&mut self, text: &str) {
        if self.settings.hints {
            self.log(&format!("{HINT_MARK}{text}"));
        }
    }

    /// Names keys written `{L}` (by the letter an action has when nothing
    /// is rebound) by the key the player bound to that action.
    pub(crate) fn name_keys(&self, text: &str) -> String {
        if !text.contains('{') {
            return text.to_string();
        }
        let mut out = text.to_string();
        for (n, (_, default)) in crate::settings::BINDINGS.iter().enumerate() {
            let name = crate::settings::key_name(*default);
            let token = format!("{{{name}}}");
            if out.contains(&token) {
                out = out.replace(&token, &crate::settings::key_name(self.settings.keys[n]));
            }
        }
        out
    }

    /// What a ghost says: in the log like anything else, but marked, and
    /// shown in the whisper colour.
    fn log_whisper(&mut self, text: &str) {
        self.log(&format!("{WHISPER_MARK}{text}"));
    }

    /// How many rows of the log no window covers.
    fn rows_for_log(&self) -> usize {
        if self.inventory_visible() {
            LOG_BY_PACK
        } else if self.camp.as_ref().is_some_and(|c| c.is_visible()) {
            LOG_BY_LIST
        } else {
            LOG_LINES
        }
    }

    fn show_log(&mut self) {
        let whisper = self.whisper_colour();
        let lines: Vec<String> = self
            .messages
            .iter()
            .map(|line| {
                // Square brackets are the label's own markup.
                let plain = line
                    .trim_start_matches([WHISPER_MARK, HINT_MARK])
                    .replace('[', "[lb]");
                if line.starts_with(WHISPER_MARK) {
                    format!("[color=#{whisper}]\u{201c}{plain}\u{201d}[/color]")
                } else if line.starts_with(HINT_MARK) {
                    format!("[color=#{HINT_COLOUR}]{plain}[/color]")
                } else {
                    plain
                }
            })
            .collect();
        let visible_lines = self.rows_for_log();
        self.log_rows = visible_lines;
        if let Some(label) = &mut self.log_label {
            // A long line folds and takes more than one row: show only as
            // many of the newest as fit, so the last word is never cut off.
            let font = label.get_theme_default_font();
            let size = label.get_theme_default_font_size();
            let across = label.get_size().x - 60.0;
            let wide = |n: usize| -> f32 {
                let plain = self.messages[n].trim_start_matches([WHISPER_MARK, HINT_MARK]);
                font.as_ref().map_or(0.0, |f| {
                    f.get_string_size_ex(plain).font_size(size).done().x
                })
            };
            let rows = |n: usize| (wide(n) / across).floor() as usize + 1;
            let mut first = lines.len();
            let mut used = 0;
            while first > 0 && used + rows(first - 1) <= visible_lines {
                first -= 1;
                used += rows(first);
            }
            // One message longer than the whole log still shows.
            let first = first.min(lines.len().saturating_sub(1));
            self.log_reach = (first..lines.len())
                .map(wide)
                .fold(0.0, f32::max)
                .min(across + 60.0);
            // Dread unsettles what has been read: the older lines tremble
            // and, past three quarters of nerve, grey. The newest line
            // always stands still, and the keys never change.
            let fear = self.world.fear();
            let shown = &lines[first..];
            let text: Vec<String> = shown
                .iter()
                .enumerate()
                .map(|(i, line)| unsettled(line, fear, shown.len() - 1 - i))
                .collect();
            label.set_text(&text.join("\n"));
        }
    }

    /// Brings labels and the inventory panel in line with the world.
    pub(crate) fn refresh_ui(&mut self) {
        self.ground_stale = true;
        let p = self.world.player().pos;
        let place = match p.level {
            _ if !self.playing => Place::Menu,
            _ if self.world.death().is_some() => Place::Dead,
            _ if self.world.at_camp() => Place::Camp,
            0 => Place::Field,
            n if self.world.is_crypt_level(n) => Place::Crypt,
            _ if self.world.sunk_here().is_some() => Place::Maze,
            2 => Place::Maze,
            _ => Place::Deep,
        };
        let night = dungeon_core::light::daylight_left(self.world.turn()) == 0;
        let fear = if self.playing && self.world.death().is_none() {
            self.world.fear()
        } else {
            dungeon_core::dread::Fear::Steady
        };
        self.audio.set_fear(fear);
        let theme = self.world.district_at(p).map(|d| d.theme().id.clone());
        self.audio.set_district(theme.as_deref());
        self.audio.set_land(self.world.land_sound(p));
        if !self.in_menu {
            self.audio.set_place(place, night);
        }
        let chant = self.playing.then(|| self.chanting()).flatten();
        self.audio.set_chant(chant);
        let burning = self.playing && self.world.carried_light().is_some();
        let feet = self.player_pixel_center();
        self.audio.set_torch(burning, feet);
        let place = if self.world.at_camp() {
            self.world.camp_plot(p).map_or_else(
                || format!("The looters' {}", self.world.camp_stage().name()),
                |plot| self.world.plot_name(plot),
            )
        } else if let Some(name) = self.world.village_place() {
            name
        } else if let Some(ground) = self.wild_name().filter(|_| p.level == 0) {
            ground
        } else if p.level == 0 {
            "Surface".to_string()
        } else if p.level > 1 && self.world.sunk_here().is_some() {
            self.sunk_name(p.level)
        } else if let Some(name) = self.world.burial_label(p) {
            format!("{name}, depth {}", p.level)
        } else {
            match self.world.district_at(p) {
                Some(district) => {
                    let mut name = district.name.clone();
                    if let Some(first) = name.get_mut(0..1) {
                        first.make_ascii_uppercase();
                    }
                    format!("{name}, depth {}", district.tier)
                }
                None => match self.world.deep_place(p) {
                    Some(place) => {
                        let mut name = place;
                        if let Some(first) = name.get_mut(0..1) {
                            first.make_ascii_uppercase();
                        }
                        format!("{name}, the deep")
                    }
                    None => crate::crypt::size_name(&self.world, p).map_or_else(
                        || format!("Underground, depth {}", p.level),
                        |size| {
                            let mut name = size.to_string();
                            if let Some(first) = name.get_mut(0..1) {
                                first.make_ascii_uppercase();
                            }
                            format!("{name}, depth {}", p.level)
                        },
                    ),
                },
            }
        };
        let day = dungeon_core::road::clock(self.world.turn());
        // The sky's weather, where there is a sky.
        let day = match self.world.weather_here() {
            Some(w) if w != dungeon_core::road::Weather::Clear => format!("{day}, {}", w.name()),
            _ => day,
        };
        let player = self.world.player();
        // Stamina, dread, light and the load are on the bars, and what ails
        // or helps the looter is on the icons beside them. Only what needs
        // an answer now is said here as well.
        let mut fight = format!("Defence {}", self.world.defence(false).0);
        if self.world.death().is_some() {
            fight += "   DEAD";
        } else if let Some(turns) = player.health.dying {
            fight += &format!(
                "   DYING: {turns} turn{} left (T to stop the bleeding)",
                if turns == 1 { "" } else { "s" }
            );
        }
        if let Some(holder) = self.world.held_by() {
            fight += &format!("   HELD by the {}", self.world.actor_name(holder));
        }
        if let Some(target) = self.live_target().filter(|_| !player.health.is_down()) {
            let actor = self.world.actor(target);
            let state = match actor.hits_taken {
                0 => "unhurt",
                1 => "hurt",
                _ => "badly hurt",
            };
            let blow = self.plain_blow();
            let chance = if blow == Blow::Shot || self.world.in_melee_reach(target) {
                format!("{}%", self.world.attack_chance(target, blow))
            } else {
                "out of reach".to_string()
            };
            fight += &format!(
                "   Target: {} ({state}), {} {chance}",
                self.world.actor_name(target),
                if blow == Blow::Shot { "shot" } else { "strike" }
            );
            if blow == Blow::Shot && self.world.must_load() {
                fight += ", not loaded";
            }
        }
        if let Some(task) = self.world.task() {
            fight += "   ";
            fight += match (task.target, task.job) {
                (Some(_), _) => "WORKING",
                (None, dungeon_core::Job::Make) => "MAKING",
                (None, dungeon_core::Job::DigGround { .. }) => "DIGGING",
                (None, dungeon_core::Job::Outdoors { work, .. }) => work.doing(),
                (None, Job::Ritual { .. }) => spells::line("ritual_ui_work"),
                _ => "RESTING",
            };
        }
        let camp = self.world.camp();
        fight += &format!(
            "   Silver {}",
            dungeon_core::camp::silver(self.world.purse())
        );
        if camp.banked > 0 {
            fight += &format!(
                " (+{} with the fence)",
                dungeon_core::camp::silver(camp.banked)
            );
        }
        // The doom clock, while she is still below and it runs.
        let story = self.world.story();
        if story.ending.is_none() && story.princess.out_day.is_none() {
            match self.world.doom_left() {
                Some(0) => fight += "   The rite on her has closed",
                Some(1) => fight += "   The rite closes tomorrow",
                Some(days) => fight += &format!("   The rite closes in {days} days"),
                None => {}
            }
        }
        if let Some(turns) = self.world.roof_left() {
            fight += &match turns {
                0 | 1 => "   The roof is coming down".to_string(),
                n => format!("   The roof comes down in {n} turns"),
            };
        }
        if p.level > 0 && !self.world.at_camp() {
            // The looter has a feel for the place, not a number.
            fight += match self.world.alarm(p.level) {
                a if a < 1.0 => "   The barrow is still",
                a if a < 4.0 => "   The barrow stirs",
                _ => "   The barrow is roused",
            };
        }
        if self.world.can_push() {
            fight += "   P: push the roll (3 stamina)";
        }
        let text = format!("{place}  ({}, {})   {day}   Keys: F1\n{fight}", p.x, p.y,);
        self.refresh_sheet();
        if let Some(label) = &mut self.status_label {
            label.set_text(&text);
        }
        self.refresh_camp();
        self.refresh_trade();
        let beside = self
            .shown_storage()
            .map(|id| self.world.container(id).width);
        if let Some(inv) = &mut self.inventory {
            inv.set_size(inventory_ui::panel_size(beside));
            inv.queue_redraw();
        }
    }

    /// The storage shown beside the pack: the one opened, or else a
    /// sack or an urn held in the hands.
    pub(crate) fn shown_storage(&self) -> Option<ContainerId> {
        self.open_storage.map(|(c, _)| c).or_else(|| {
            [
                dungeon_core::EquipSlot::OffHand,
                dungeon_core::EquipSlot::MainHand,
            ]
            .into_iter()
            .filter_map(|s| self.world.player().equipment[s.index()])
            .find_map(|i| self.world.item(i).container)
        })
    }

    fn set_inventory_visible(&mut self, visible: bool) {
        self.pack_for_storage = false;
        if !visible {
            self.open_storage = None;
        } else if self.open_storage.is_none() {
            // Something that already stands open beside the looter is
            // looked into with the pack: nearest first, underfoot before
            // the rest, so nothing has to be shut and opened again.
            let here = self.world.player().pos;
            self.open_storage = self
                .world
                .structures()
                .filter(|(_, s)| {
                    s.state == OpenState::Open
                        && s.pos.is_adjacent(here)
                        && self.world.camp_edge(here, s.pos)
                })
                .filter_map(|(_, s)| Some((s.container?, s.pos)))
                .filter(|(c, _)| self.world.storage_in_reach(*c))
                .min_by_key(|(_, pos)| pos.distance(here));
        }
        if let Some(inv) = &mut self.inventory {
            if visible && !inv.is_visible() {
                inv.bind_mut().reset();
            }
            inv.set_visible(visible);
        }
        self.show_log();
        self.refresh_ui();
    }

    /// The keys of the pack screen: Tab goes round the things on it, and
    /// W, B, D and A act on the one under the pointer or chosen with
    /// Tab. True when the key was one of them.
    fn pack_key(&mut self, key: Key, shift: bool) -> bool {
        use dungeon_core::ItemDest;
        let storage = self.shown_storage();
        let Some(mut inv) = self.inventory.clone() else {
            return false;
        };
        if key == Key::ESCAPE && inv.bind_mut().cancel_drag() {
            return true;
        }
        if inv.bind().dragging() && key != Key::N {
            return matches!(
                key,
                Key::TAB
                    | Key::SPACE
                    | Key::F3
                    | Key::ENTER
                    | Key::KP_ENTER
                    | Key::W
                    | Key::B
                    | Key::D
                    | Key::A
            );
        }
        let pointed = inv.bind().pointed(&self.world, storage);
        match key {
            Key::SPACE | Key::MENU => {
                let corner = inv.bind().menu_corner(&self.world, storage);
                self.pack_menu(corner);
            }
            Key::TAB => {
                let all = InventoryUi::items_in_order(&self.world, storage);
                let at = pointed.and_then(|p| all.iter().position(|i| *i == p));
                let next = match (at, all.len()) {
                    (_, 0) => None,
                    (None, n) => Some(if shift { n - 1 } else { 0 }),
                    (Some(i), n) => Some(if shift { (i + n - 1) % n } else { (i + 1) % n }),
                };
                inv.bind_mut().select(&self.world, next.map(|i| all[i]));
            }
            Key::N => {
                // The next thing in reach that can be looked into, so
                // a thing held on the pointer can go from a chest
                // straight into a hired hand's pack.
                let all = self.world.storages_in_reach();
                let at = storage.and_then(|s| all.iter().position(|c| *c == s));
                let next = match (at, all.len()) {
                    (_, 0) => None,
                    (None, _) => Some(all[0]),
                    (Some(i), n) => Some(all[(i + 1) % n]),
                };
                if let Some(pos) = next.and_then(|c| self.world.storage_pos(c)) {
                    self.open_storage = next.map(|c| (c, pos));
                }
                self.refresh_ui();
            }
            Key::A => {
                // Everything out of what stands open, or else off the
                // ground, for as long as the bag takes it.
                let Some(bag) = self.world.player_bag() else {
                    self.log("You have no bag to take things into.");
                    return true;
                };
                let from = self.world.pack_pickups(storage);
                if from.is_empty() {
                    self.log("There is nothing here to take.");
                }
                for item in from {
                    if self.world.death().is_some() || self.world.player().health.is_down() {
                        break;
                    }
                    self.act(Action::MoveItem(item, ItemDest::Container(bag, None)));
                }
            }
            Key::F3 => {
                if self.world.player_bag().is_some() {
                    self.act(Action::TidyBag);
                    inv.bind_mut().select(&self.world, pointed);
                } else {
                    self.log("You have no bag to put it in.");
                }
            }
            Key::W | Key::B | Key::D | Key::ENTER | Key::KP_ENTER => {
                let Some(item) = pointed else {
                    self.log("Point at a thing, or choose one with Tab, first.");
                    return true;
                };
                // Quick transfer never drops an item. With no open storage
                // the same gesture readies gear or puts it back in the bag.
                let mut target = None;
                let key = if matches!(key, Key::ENTER | Key::KP_ENTER) {
                    let in_bag = self
                        .world
                        .player_bag()
                        .is_some_and(|id| self.world.container(id).contains(item));
                    if in_bag {
                        target = storage;
                        if storage.is_some() {
                            Key::B
                        } else {
                            Key::W
                        }
                    } else if self
                        .world
                        .item(item)
                        .kind
                        .equip_slots()
                        .contains(&dungeon_core::EquipSlot::Bag)
                        && self.world.player_bag().is_none()
                    {
                        Key::W
                    } else {
                        Key::B
                    }
                } else {
                    key
                };
                let dest = match key {
                    Key::W => {
                        let slots = self.world.item(item).kind.equip_slots();
                        // An empty place before one that is taken.
                        let slot = slots
                            .iter()
                            .find(|s| self.world.player().equipment[s.index()].is_none())
                            .or(slots.first());
                        match slot {
                            Some(slot) => ItemDest::Equip(*slot),
                            None => {
                                self.log("That is not a thing to wear or wield.");
                                return true;
                            }
                        }
                    }
                    Key::B => match target.or_else(|| self.world.player_bag()) {
                        Some(bag) => ItemDest::Container(bag, None),
                        None => {
                            self.log("You have no bag to put it in.");
                            return true;
                        }
                    },
                    _ => ItemDest::Ground,
                };
                self.act(Action::MoveItem(item, dest));
                inv.bind_mut().select(&self.world, Some(item));
            }
            _ => return false,
        }
        self.refresh_ui();
        true
    }

    /// The pack screen is wide and lies over the middle of the view.
    /// While it is up the view slides so that the looter, and whatever
    /// they are looking into, stand in the strip that is left beside it.
    fn keep_the_looter_in_view(&mut self) {
        // The pack came up over the sheet: the sheet gives way.
        if self.inventory_visible() {
            if let Some(sheet) = &mut self.sheet_panel {
                if sheet.is_visible() {
                    sheet.set_visible(false);
                }
            }
        }
        let shift = match &self.inventory {
            Some(pack) if pack.is_visible() => {
                let width = self.base().get_viewport_rect().size.x;
                let edge = pack.get_position().x + pack.get_size().x;
                // No room beside it: leave the view alone.
                if width - edge < 2.0 * TILE * self.zoom {
                    0.0
                } else {
                    (edge + width) / 2.0 - width / 2.0
                }
            }
            _ => 0.0,
        };
        // Frame both sides of the conversation above the reply panel.
        let offset = if self.dialogue_open() {
            crate::dialogue_ui::CAMERA_OFFSET
        } else {
            Vector2::new(-shift, 0.0)
        };
        // At rest the map lies on whole pixels of the screen.
        let stretch = self.stretch();
        let centre = self.base().get_viewport_rect().size / 2.0 * stretch;
        let slide = offset * stretch;
        let offset = Vector2::new(
            crate::zoom::whole(centre.x, slide.x),
            crate::zoom::whole(centre.y, slide.y),
        ) / (self.zoom * stretch.x).round();
        if let Some(camera) = &mut self.camera {
            if camera.get_offset() != offset {
                camera.set_offset(offset);
            }
        }
    }

    pub(crate) fn inventory_visible(&self) -> bool {
        self.inventory.as_ref().is_some_and(|i| i.is_visible())
    }

    /// Whether a panel stands over the map, where the minimap would be
    /// in the way.
    fn any_panel_open(&self) -> bool {
        let shown = |p: &Option<Gd<godot::classes::PanelContainer>>| {
            p.as_ref().is_some_and(|p| p.is_visible())
        };
        shown(&self.sheet_panel)
            || shown(&self.help_panel)
            || shown(&self.death_panel)
            || shown(&self.ending_panel)
            || self.inventory_visible()
            || self.dialogue_open()
            || self.camp.as_ref().is_some_and(|c| c.is_visible())
            || self.trade.as_ref().is_some_and(|c| c.is_visible())
            || self.map.as_ref().is_some_and(|m| m.is_visible())
            || self.codex.as_ref().is_some_and(|m| m.is_visible())
            || self.states_open()
    }

    /// The belt's keys: 1 and 2 use what hangs there, or draw it into a
    /// hand.
    fn belt_key(&mut self, n: usize) {
        match self.world.belt_action(n) {
            Some(action) => self.act(action),
            None if self.world.belt_slot(n).is_some() => {
                self.log("That cannot be used, nor held in a hand.")
            }
            None => self.log("Nothing hangs at the belt there."),
        }
    }

    /// The chosen target if it is still alive and in view.
    pub(crate) fn live_target(&self) -> Option<ActorId> {
        self.target.filter(|t| {
            let actor = self.world.actor(*t);
            actor.alive && self.world.is_visible(actor.pos)
        })
    }

    /// Creatures in view, nearest first.
    fn creatures_in_view(&self) -> Vec<ActorId> {
        let here = self.world.player().pos;
        let mut seen: Vec<(i32, ActorId)> = self
            .world
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.kind.stats().is_some()
                    && self.world.hand_of(*id).is_none()
                    // What looks like a heap of bones or stones is not marked.
                    && (a.revealed || a.kind.lies_as().is_none())
                    && self.world.is_visible(a.pos)
            })
            .map(|(id, a)| ((a.pos.x - here.x).pow(2) + (a.pos.y - here.y).pow(2), id))
            .collect();
        seen.sort();
        seen.into_iter().map(|(_, id)| id).collect()
    }

    /// Tab: the next creature in view, nearest first.
    fn cycle_target(&mut self) {
        let seen = self.creatures_in_view();
        let next = match self
            .live_target()
            .and_then(|t| seen.iter().position(|s| *s == t))
        {
            Some(i) => seen.get((i + 1) % seen.len().max(1)),
            None => seen.first(),
        };
        self.target = next.copied();
        match self.target {
            Some(t) => {
                let line = format!("You mark the {}.", self.world.actor_name(t));
                self.log(&line);
            }
            None => self.log("There is nothing in sight to fight."),
        }
        self.refresh_ui();
    }

    /// A shot with a bow in hand, a strike with anything else.
    fn plain_blow(&self) -> Blow {
        if self.world.wielded().1.ranged {
            Blow::Shot
        } else {
            Blow::Strike
        }
    }

    /// The attack keys: goes for the marked creature, or the nearest.
    fn attack(&mut self, blow: Blow) {
        if self.live_target().is_none() {
            self.target = self.creatures_in_view().first().copied();
        }
        match self.live_target() {
            Some(target) => self.act(Action::Interact(
                InteractionTarget::Actor(target),
                Interaction::Attack(blow),
            )),
            None => self.log("There is nothing in sight to fight."),
        }
    }

    /// Keys 3 and 4: a move of the weapon in hand, at the marked creature
    /// or the nearest it can be made against.
    fn weapon_move(&mut self, n: usize) {
        match self.world.nth_move(n) {
            Ok(m) => {
                if self.live_target().is_none() {
                    self.target = self
                        .creatures_in_view()
                        .into_iter()
                        .find(|id| self.world.move_barred(*id, m).is_none());
                }
                self.attack(Blow::Move(m));
            }
            Err(why) => self.log(&why),
        }
    }

    /// Shows how the expedition ended.
    fn show_death(&mut self, report: Option<&dungeon_core::legacy::Aftermath>) {
        let Some(report) = report else {
            return;
        };
        if let Err(e) = dungeon_core::save::record_death(self.save_dir(), &self.world) {
            self.log(&e.to_string());
        }
        self.close_region();
        self.close_context();
        let layout = self.theme.as_ref().and_then(|t| {
            pages::death(report, t, self.settings.font_size(), |s| self.name_keys(s))
        });
        if let Some(page) = &mut self.death_page {
            page.bind_mut().show_page(layout);
        }
        if let Some(panel) = &mut self.death_panel {
            panel.reset_size();
            panel.set_visible(true);
        }
        self.set_inventory_visible(false);
    }

    /// Whether the ending is on the screen.
    fn ending_open(&self) -> bool {
        self.ending_panel.as_ref().is_some_and(|p| p.is_visible())
    }

    /// Shows the story's ending: who is left, in a picture; the ending
    /// and its closing; the campaign's numbers. Enter goes on playing.
    fn show_ending(&mut self) {
        let Some(sheet) = self.world.ending_sheet() else {
            return;
        };
        let layout = self
            .theme
            .as_ref()
            .and_then(|t| pages::ending(&sheet, t, self.settings.font_size()));
        if let Some(page) = &mut self.ending_page {
            page.bind_mut().show_page(layout);
        }
        // Who is left: the princess, bright if she came home; the
        // sorceress, if she had a hand in it; the Wyrm, bright while it
        // is not dead.
        let dim = Color::from_rgba(0.3, 0.3, 0.35, 0.8);
        let wyrm_lives = matches!(sheet.wyrm.as_str(), "alive" | "bound" | "held");
        let mut stills = vec![if sheet.rescued {
            ("princess_free", Color::WHITE)
        } else {
            ("princess", dim)
        }];
        if sheet.aided {
            stills.push(("blood sorceress", Color::WHITE));
        }
        stills.push(("lich dragon", if wyrm_lives { Color::WHITE } else { dim }));
        // The ending's own picture, where there is one; else who is left.
        let scene = dungeon_core::after::After::of(&sheet.id)
            .and_then(|a| self.art.ending_picture(a.key()));
        if let Some(picture) = &mut self.ending_picture {
            for mut child in picture.get_children().iter_shared() {
                child.queue_free();
            }
            if let Some(scene) = scene {
                let mut frame = godot::classes::TextureRect::new_alloc();
                frame.set_texture(&scene);
                frame.set_custom_minimum_size(Vector2::new(480.0, 160.0));
                frame.set_expand_mode(godot::classes::texture_rect::ExpandMode::IGNORE_SIZE);
                frame.set_stretch_mode(
                    godot::classes::texture_rect::StretchMode::KEEP_ASPECT_CENTERED,
                );
                frame.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
                picture.add_child(&frame);
                stills.clear();
            }
            for (name, tint) in stills {
                let Some(still) = self.art.creature_still(name) else {
                    continue;
                };
                let mut frame = godot::classes::TextureRect::new_alloc();
                frame.set_texture(&still);
                frame.set_custom_minimum_size(Vector2::new(160.0, 160.0));
                frame.set_expand_mode(godot::classes::texture_rect::ExpandMode::IGNORE_SIZE);
                frame.set_stretch_mode(
                    godot::classes::texture_rect::StretchMode::KEEP_ASPECT_CENTERED,
                );
                frame.set_texture_filter(godot::classes::canvas_item::TextureFilter::NEAREST);
                frame.set_modulate(tint);
                picture.add_child(&frame);
            }
        }
        if let Some(panel) = &mut self.ending_panel {
            panel.set_visible(true);
        }
        self.set_inventory_visible(false);
        self.audio.play("ui_open");
        if let Some(cue) = self
            .world
            .after()
            .and_then(|a| crate::midi::Cue::ending(a.key()))
        {
            self.audio.sting(cue);
        }
    }

    fn open_audience(&mut self) {
        self.open_dialogue(dungeon_core::dialogue::Topic::Audience(None), None);
    }

    fn close_ending(&mut self) {
        if let Some(panel) = &mut self.ending_panel {
            panel.set_visible(false);
        }
        self.refresh_ui();
    }

    /// Back to character creation with a fresh field.
    fn begin_again(&mut self) {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        // The world stays as the dead looter left it: the next one
        // wakes in its camp.
        self.close_camp();
        self.close_map();
        self.close_region();
        self.playing = false;
        self.sneaking = false;
        self.running = false;
        self.target = None;
        self.messages.clear();
        if let Some(label) = &mut self.log_label {
            label.set_text("");
        }
        if let Some(panel) = &mut self.death_panel {
            panel.set_visible(false);
        }
        if self.world.forgiving() {
            // The same looter, carried home: play goes straight on.
            let said = self.world.wake_spared();
            self.settle_home();
            self.clear_the_ground();
            self.enter_play();
            self.save_now();
            for event in said {
                if let Event::Message(text) = event {
                    self.log(&text);
                }
            }
            self.refresh_ui();
            return;
        }
        self.make_heir();
        self.refresh_ui();
    }

    fn on_key(&mut self, key: Key, echo: bool, shift: bool) {
        // Any key lays long work down, and does nothing else.
        if self.world.task().is_some() || self.world.walk().is_some() {
            if !echo {
                self.act(Action::Stop);
            }
            return;
        }
        // A number answers the Use key's question; anything else
        // withdraws it.
        if !(self.choices.is_empty() && self.choice_groups.is_empty()) && !echo {
            let choices = std::mem::take(&mut self.choices);
            let groups = std::mem::take(&mut self.choice_groups);
            let digits = [
                Key::KEY_1,
                Key::KEY_2,
                Key::KEY_3,
                Key::KEY_4,
                Key::KEY_5,
                Key::KEY_6,
                Key::KEY_7,
                Key::KEY_8,
                Key::KEY_9,
            ];
            let picked = digits.iter().position(|d| *d == key);
            if let Some((target, action)) = picked.and_then(|n| choices.get(n)).copied() {
                self.perform(target, action);
                return;
            }
            // The thing is named: now what to do with it.
            if let Some((group, side)) = picked.and_then(|n| groups.into_iter().nth(n)) {
                let sides = vec![side; group.len()];
                self.offer(group, sides);
                return;
            }
            // Escape withdraws the question and does nothing more.
            if key == Key::ESCAPE {
                self.log("You leave it.");
                return;
            }
        }
        // The list of keys goes away at the next key, whatever it is.
        if let Some(help) = &mut self.help_panel {
            if help.is_visible() {
                if !echo {
                    help.set_visible(false);
                }
                return;
            }
        }
        let dir = match key {
            Key::KP_1 | Key::END => Some(Dir8::SW),
            Key::KP_2 | Key::DOWN => Some(Dir8::S),
            Key::KP_3 | Key::PAGEDOWN => Some(Dir8::SE),
            Key::KP_4 | Key::LEFT => Some(Dir8::W),
            Key::KP_6 | Key::RIGHT => Some(Dir8::E),
            Key::KP_7 | Key::HOME => Some(Dir8::NW),
            Key::KP_8 | Key::UP => Some(Dir8::N),
            Key::KP_9 | Key::PAGEUP => Some(Dir8::NE),
            _ => None,
        };
        if let Some((_, cursor, _)) = &mut self.aim {
            if let Some(d) = dir {
                let (dx, dy) = d.delta();
                let next = cursor.offset(dx, dy);
                if self.world.current_level().cell(next.x, next.y).is_some() {
                    *cursor = next;
                }
            } else if !echo {
                let at = *cursor;
                match key {
                    Key::ESCAPE => self.aim = None,
                    Key::ENTER | Key::KP_ENTER | Key::KP_5 | Key::SPACE => self.confirm_aim(at),
                    _ => {}
                }
            }
            return;
        }
        if self.choosing_dig && echo {
            return;
        }
        if !echo && !self.choosing_dig && matches!(key, Key::KEY_1 | Key::KEY_2) {
            self.belt_key(if key == Key::KEY_1 { 0 } else { 1 });
            return;
        }
        if !echo && !self.choosing_dig && matches!(key, Key::KEY_3 | Key::KEY_4) {
            self.weapon_move(if key == Key::KEY_3 { 0 } else { 1 });
            return;
        }
        if !echo
            && !self.choosing_dig
            && (key == Key::F1 || key == Key::QUESTION || (shift && key == Key::SLASH))
        {
            self.show_keys();
            return;
        }
        // The stair underfoot: < or >.
        if !echo
            && !self.choosing_dig
            && (matches!(key, Key::LESS | Key::GREATER)
                || (shift && matches!(key, Key::COMMA | Key::PERIOD)))
        {
            if key != Key::GREATER
                && !(shift && key == Key::PERIOD)
                && (self.world.on_open_land(self.world.player().pos)
                    || self.world.on_first_cairns())
            {
                self.back_to_country();
            } else {
                // `<` is no way down, nor `>` a way up, to a stair that is
                // still a step off.
                let up = key != Key::GREATER && !(shift && key == Key::PERIOD);
                let here = self.world.player().pos;
                let other = self.world.stair_beside().is_some_and(|d| {
                    let at = here.offset(d.delta().0, d.delta().1);
                    let change = self.world.current_level().tile(at.x, at.y).level_change();
                    change.is_some_and(|c| (c < 0) != up)
                });
                let on = self
                    .world
                    .current_level()
                    .tile(here.x, here.y)
                    .level_change()
                    .is_some();
                if other && !on {
                    self.log("There is no such way where you stand.");
                } else {
                    self.act(Action::TakeStair);
                }
            }
            return;
        }
        if std::mem::take(&mut self.choosing_dig) {
            let here = self.world.player().pos;
            if let Some(dir) = dir {
                let (dx, dy) = dir.delta();
                self.act(Action::Dig(here.offset(dx, dy)));
            } else if matches!(
                key,
                Key::KP_5 | Key::KEY_5 | Key::PERIOD | Key::KP_PERIOD | Key::ENTER | Key::KP_ENTER
            ) {
                self.act(Action::Dig(here));
            }
            return;
        }
        if let Some(dir) = dir {
            self.act(if shift {
                Action::StepBack(dir)
            } else if self.sneaking {
                Action::Sneak(dir)
            } else if self.running && self.world.runs().is_ok() {
                Action::Run(dir)
            } else {
                Action::Move(dir)
            });
            return;
        }
        if matches!(key, Key::KP_5 | Key::KEY_5 | Key::PERIOD | Key::KP_PERIOD) {
            self.act(Action::Wait);
            return;
        }
        if echo {
            return;
        }
        if self.inventory_visible() && self.pack_key(key, shift) {
            return;
        }
        match key {
            Key::F4 => self.review_lessons(),
            Key::I => self.set_inventory_visible(!self.inventory_visible()),
            Key::C => {
                let show = self.sheet_panel.as_ref().is_some_and(|s| !s.is_visible());
                // There is not room for the sheet beside the pack.
                if show && self.inventory_visible() {
                    self.set_inventory_visible(false);
                }
                self.toggle_sheet();
            }
            Key::A => {
                if let Some(states) = &mut self.states {
                    states.bind_mut().open_list();
                }
            }
            Key::L => match self.world.light_command() {
                Some((item, what)) => {
                    self.act(Action::Interact(InteractionTarget::Item(item), what))
                }
                None => self.log("You have nothing to light."),
            },
            Key::J if !self.running && self.world.runs().is_err() => {
                self.log(&self.world.runs().unwrap_err());
            }
            Key::J => {
                self.running = !self.running;
                self.sneaking = false;
                self.log(if self.running && self.world.riding().is_some() {
                    "You give it its head: half the time a step for as long as its wind lasts, and heard further off."
                } else if self.running {
                    "You run: half the time a step, a point of stamina each, and heard further off."
                } else {
                    "You walk on at your usual pace."
                });
                self.refresh_ui();
            }
            Key::S => {
                self.running = false;
                self.sneaking = !self.sneaking;
                self.log(if self.sneaking {
                    "You go carefully now: slower, and far quieter."
                } else {
                    "You walk on at your usual pace."
                });
                self.refresh_ui();
            }
            Key::E => self.act(Action::Search),
            Key::W => {
                if self.world.at_camp()
                    || self
                        .world
                        .best_tool(dungeon_core::ItemKind::Shovel)
                        .is_none()
                {
                    self.act(Action::Dig(self.world.player().pos));
                } else {
                    self.choosing_dig = true;
                    self.log(dungeon_core::dig::dig_prompt());
                }
            }
            Key::R => self.act(Action::Rest),
            Key::N if !echo => self.act(self.world.mount_key()),
            Key::D if !echo => self.talk_to_ghost(),
            Key::V => self.act(Action::SetPace(self.world.chosen_pace().next())),
            Key::Q => self.act(Action::Listen),
            Key::M if !echo => {
                if self.world.at_camp() && self.world.region().is_some() {
                    self.open_region();
                } else {
                    self.open_map();
                }
            }
            Key::O if !echo => self.open_orders(),
            Key::Z if !echo => self.open_rites(),
            Key::B if !echo => self.open_making(),
            Key::U if !echo => self.open_journal(),
            Key::K if !echo => {
                if self
                    .world
                    .best_tool(dungeon_core::ItemKind::Chalk)
                    .is_none()
                {
                    self.log("You have no chalk.");
                } else {
                    self.chalking = Some(String::new());
                    self.show_chalking();
                }
            }
            Key::X => self.use_in_reach(),
            // Pick up what lies underfoot.
            Key::COMMA => {
                let here = self.world.player().pos;
                if self
                    .world
                    .current_level()
                    .cell(here.x, here.y)
                    .is_some_and(|c| !c.items.is_empty())
                {
                    self.perform(InteractionTarget::ItemsAt(here), Interaction::TakeAll);
                } else {
                    // Nothing underfoot, but it may lie a step off.
                    let (choices, sides) = self.loose_beside();
                    if choices.is_empty() {
                        self.log("There is nothing at your feet to pick up.");
                    } else {
                        self.offer(choices, sides);
                    }
                }
            }
            Key::TAB => self.cycle_target(),
            Key::F => self.attack(self.plain_blow()),
            Key::H => self.attack(Blow::Heavy),
            Key::G => self.act(Action::Guard),
            Key::T => self.act(Action::Treat),
            Key::P => self.act(Action::Push),
            Key::Y => self.act(Action::Parley(dungeon_core::faction::Approach::Yield)),
            Key::ESCAPE if self.inventory_visible() => self.set_inventory_visible(false),
            Key::ESCAPE | Key::F10 => self.open_menu(String::new()),
            Key::KP_ADD | Key::EQUAL | Key::PLUS => self.step_zoom(true),
            Key::KP_SUBTRACT | Key::MINUS => self.step_zoom(false),
            _ => {}
        }
    }

    /// What the window scales the game's 1280 by 720 by. The two ways
    /// may differ by a hair, where the window is not a whole 16 to 9.
    fn stretch(&self) -> Vector2 {
        self.base()
            .get_viewport()
            .map(|v| v.get_stretch_transform().scale())
            .filter(|s| s.x > 0.0 && s.y > 0.0)
            .unwrap_or(Vector2::ONE)
    }

    /// Shows the map as close as asked, or at the step nearest to it.
    fn set_zoom(&mut self, zoom: f32) {
        let stretch = self.stretch();
        let step = crate::zoom::nearest(stretch.x, zoom);
        self.zoom_wish = zoom;
        self.zoom = step as f32 / stretch.x;
        if let Some(camera) = &mut self.camera {
            camera.set_zoom(Vector2::splat(step as f32) / stretch);
        }
    }

    /// One step closer or farther.
    fn step_zoom(&mut self, closer: bool) {
        let stretch = self.stretch().x;
        let now = crate::zoom::nearest(stretch, self.zoom);
        self.set_zoom(crate::zoom::next(stretch, now, closer) as f32 / stretch);
    }

    /// Sends one player action to the world and plays back what happened.
    pub(crate) fn act(&mut self, action: Action) {
        self.quiet_walk = match action {
            Action::Travel(..) => std::mem::take(&mut self.clicked),
            Action::Continue => self.quiet_walk,
            _ => false,
        };
        // Settle before opening a map or shelving the current field.
        if self.world.at_camp()
            && self.world.by_signpost()
            && matches!(
                action,
                Action::Interact(_, Interaction::Travel) | Action::TakeWay(_)
            )
        {
            if let Some(topic) = self.world.goods_question() {
                self.open_dialogue(topic, None);
                return;
            }
        }
        // A signpost is read with the map in hand. The scripted runs that
        // are about something else walk the whole way at once.
        if matches!(action, Action::Interact(_, Interaction::Travel))
            && self.world.region().is_some()
            && !std::mem::take(&mut self.qa_whole_walk)
        {
            self.open_region();
            return;
        }
        if let Action::TakeWay(n) = action {
            if self.world.region().is_some_and(|r| r.here != n as usize) {
                self.walk_to_field(n as usize);
                return;
            }
        }
        let abroad = self.world.abroad().is_some();
        let stood = self.world.player().pos;
        let events = self.perform_recorded(action);
        // A bed somebody offers may be at the other end of the village.
        if matches!(action, Action::Say(_)) && self.world.player().pos != stood {
            let target = self.player_pixel_center();
            if let Some(camera) = &mut self.camera {
                camera.set_position(target);
                camera.reset_smoothing();
            }
        }
        if matches!(
            action,
            Action::AnswerGhost(..)
                | Action::AnswerRoad(_)
                | Action::AnswerGuide(_)
                | Action::Audience(_)
                | Action::AskFighter(_)
                | Action::Say(_)
                | Action::Learn(..)
                | Action::Home(_)
                | Action::Interact(_, Interaction::SleepHome)
        ) && !events.iter().any(|e| matches!(e, Event::Dialogue(_)))
        {
            self.close_dialogue();
        }
        self.feedback.start(&self.world, &events);
        if let Some(trace) = &mut self.probe_trace {
            trace.clone_from(&events);
        }
        let mut save_due = matches!(
            action,
            Action::DivideSilver(..)
                | Action::LeaveCairns
                | Action::KeepFinds(..)
                | Action::AnswerGuide(_)
                | Action::Audience(_)
                | Action::AskFighter(_)
                | Action::Say(_)
                | Action::Learn(..)
                | Action::Home(_)
                | Action::Interact(_, Interaction::SleepHome)
        ) || self.world.turn()
            >= self.saved_turn + dungeon_core::save::AUTOSAVE_TURNS;
        let underground = self.world.player().pos.level > 0 && !self.world.at_camp();
        let mut dialogue_roll = None;
        let mut over_the_edge = None;
        let mut stand = None;
        let crew = events
            .iter()
            .any(|e| matches!(e, Event::Dialogue(dungeon_core::dialogue::Topic::Crew(..))));
        let aftermath = self.world.aftermath(&events);
        for event in events {
            match event {
                Event::Message(text)
                    if self.quiet_walk
                        && (text.starts_with(dungeon_core::travel::SET_OUT)
                            || text == dungeon_core::travel::ARRIVED) => {}
                Event::Message(text) => self.log(&text),
                Event::ContainerOpened(c) => {
                    self.looked_into.insert(c);
                    if let Some(pos) = self.world.storage_pos(c) {
                        self.open_storage = Some((c, pos));
                        if !self.inventory_visible() {
                            self.pack_for_storage = true;
                        }
                        if let Some(inv) = &mut self.inventory {
                            if !inv.is_visible() {
                                inv.bind_mut().reset();
                            }
                            inv.set_visible(true);
                        }
                        self.show_log();
                    }
                }
                Event::ContainerClosed(c) => {
                    if self.open_storage.is_some_and(|(open, _)| open == c) {
                        self.open_storage = None;
                    }
                }
                Event::ActorMoved { actor, to, .. } => {
                    if actor == ActorId::PLAYER {
                        let target = self.player_pixel_center();
                        if let Some(camera) = &mut self.camera {
                            camera.set_position(target);
                        }
                        // Chalk underfoot is read in passing, unless the
                        // looter is walking a way they know.
                        let words = self
                            .world
                            .marks()
                            .iter()
                            .find(|m| m.chalk && m.pos == to && !m.text.is_empty())
                            .map(|m| m.text.clone());
                        if let Some(words) = words.filter(|_| self.world.walk().is_none()) {
                            self.log(&format!("Chalked here: {words}"));
                        }
                    }
                }
                Event::LevelChanged { down } => {
                    save_due = true;
                    let target = self.player_pixel_center();
                    if let Some(camera) = &mut self.camera {
                        camera.set_position(target);
                        camera.reset_smoothing();
                    }
                    // Only a stair that comes out on the field reaches the
                    // sky; the others go between depths of the dark.
                    let level = self.world.player().pos.level;
                    self.log(if self.world.is_open_sky(level) {
                        "You are back under the sky."
                    } else if !down {
                        "You climb toward the light, still under the earth."
                    } else if level == 1 {
                        "You are under the earth."
                    } else {
                        "You go deeper under the earth."
                    });
                }
                Event::Retiring => self.make_heir_of_living(),
                // The king is heard first, if he has a daughter to thank
                // the looter for.
                Event::Ending if self.world.audience_waiting() => self.open_audience(),
                Event::Ending => self.show_ending(),
                Event::Hint(text) => self.log_hint(&text),
                Event::Beat(id) => match id.as_str() {
                    "buyer_unveils" => self.audio.sting(crate::midi::Cue::Unveiled),
                    "way_down" => self.audio.sting(crate::midi::Cue::ActThree),
                    _ => {}
                },
                Event::Dialogue(topic) => self.open_dialogue(topic, dialogue_roll.take()),
                // Trade is available. The business reply opens the counter.
                Event::Trade(_) => {}
                Event::Travelled { .. } => {
                    save_due = true;
                    self.close_camp();
                    let target = self.player_pixel_center();
                    if let Some(camera) = &mut self.camera {
                        camera.set_position(target);
                        camera.reset_smoothing();
                    }
                }
                Event::Edge(to, place) => over_the_edge = Some((to, place)),
                Event::Stand(trouble) => stand = Some(trouble),
                Event::Paid => self.audio.play("trade_coins"),
                Event::Advanced => self.audio.play("check_critical"),
                Event::Blocked | Event::Cast(_) | Event::Hurled { .. } => {}
                Event::Check(roll) => {
                    self.audio.play("dice_roll");
                    self.audio
                        .play(match (roll.success, roll.critical, roll.fumble) {
                            (_, true, _) => "check_critical",
                            (_, _, true) => "check_fumble",
                            (true, ..) => "check_success",
                            (false, ..) => "check_fail",
                        });
                    self.log(&roll.describe());
                    if matches!(
                        action,
                        Action::Reply(_)
                            | Action::Say(_)
                            | Action::Confide(_)
                            | Action::DivideSilver(..)
                            | Action::KeepFinds(..)
                            | Action::BargainWith(
                                _,
                                dungeon_core::burglars::Offer::Haggle
                                    | dungeon_core::burglars::Offer::HaggleShare
                            )
                    ) {
                        dialogue_roll = Some(roll);
                    }
                }
                Event::Attack(roll) => {
                    self.audio.play("dice_roll");
                    self.log(&roll.describe());
                }
                Event::Strike(s) => {
                    // A blow aimed at the looter rings on a shield it
                    // missed, or on the mail it found.
                    if s.defender.id == ActorId::PLAYER {
                        use dungeon_core::fight::Impact;
                        let miss = matches!(s.impact, Impact::Miss | Impact::Fumble);
                        let px = self.player_pixel_center();
                        if miss && self.world.shield_held() {
                            self.audio.play_at("block_shield", px, 0.0);
                        } else if !miss && self.world.worn_loud() > 0 {
                            self.audio.play_at("hit_metal", px, 0.0);
                        }
                    }
                }
                Event::Sound { sound, at } => {
                    let px = (Vector2::new(at.x as f32, at.y as f32) + Vector2::splat(0.5)) * TILE;
                    let own_step = at == self.world.player().pos
                        && matches!(sound, Sound::Step | Sound::SneakStep);
                    let gain = if sound == Sound::SneakStep { -9.0 } else { 0.0 };
                    // Work run fast: one blow heard in four or so.
                    let toil = matches!(
                        sound,
                        Sound::PickStrike | Sound::ShovelDig | Sound::CrowbarPry | Sound::GateLift
                    );
                    if toil && self.anim_time - self.work_sound_at < 0.3 {
                        continue;
                    }
                    if toil {
                        self.work_sound_at = self.anim_time;
                    }
                    // Feet in the shallows splash.
                    let wading = matches!(sound, Sound::Step | Sound::SneakStep)
                        && matches!(
                            self.world.levels.get(at.level).map(|l| l.tile(at.x, at.y)),
                            Some(dungeon_core::Tile::Water { .. })
                        );
                    let id = if wading {
                        "step_water"
                    } else if matches!(sound, Sound::Step | Sound::SneakStep)
                        && self.world.on_the_logs(at)
                    {
                        "step_logs"
                    } else if own_step && self.world.riding().is_some() {
                        if self.gallops() {
                            "hooves_run"
                        } else {
                            "hooves_walk"
                        }
                    } else {
                        sound_id(sound, underground)
                    };
                    self.audio.play_at(id, px, gain);
                    if own_step && self.world.worn_loud() > 0 {
                        self.audio.play_at("mail_jingle", px, gain);
                    }
                }
                Event::Parley if crew => {}
                Event::Parley => {
                    self.set_inventory_visible(false);
                    self.audio.play("ui_open");
                    self.open_parley();
                }
                Event::Whisper(text) => {
                    self.audio.play("whisper");
                    self.log_whisper(&text);
                }
                Event::Heard(heard) => {
                    let listener = self.player_pixel_center();
                    self.audio.play_heard(&heard, listener);
                    self.log(&heard.describe());
                }
                Event::Spotted(_) => {}
                Event::Lost(actor) => {
                    if self.world.is_visible(self.world.actor(actor).pos) {
                        let line = format!(
                            "The {} has lost you. It turns away.",
                            self.world.actor_name(actor)
                        );
                        self.log(&line);
                    }
                }
                Event::ActorDied(actor) => {
                    let fallen = self.world.actor(actor);
                    if matches!(
                        fallen.kind,
                        ActorKind::BarrowLord | ActorKind::HandOfTheLich | ActorKind::LichDragon
                    ) && fallen.pos.level == self.world.player().pos.level
                        && self.world.death().is_none()
                    {
                        self.audio.victory();
                    }
                    if self.target == Some(actor) {
                        self.target = None;
                    }
                }
                Event::Died(_) => self.show_death(aftermath.as_ref()),
            }
        }
        // The king has ridden home. The ending follows.
        if action == Action::Audience(dungeon_core::audience::Ask::Leave) {
            self.show_ending();
        }
        if save_due {
            self.save_now();
        }
        // Walking away from an open chest puts it out of reach.
        if self
            .open_storage
            .is_some_and(|(c, _)| !self.world.storage_in_reach(c))
        {
            self.open_storage = None;
        }
        // A pack screen that came up to show a chest goes with the
        // chest, and does not stay over the looter.
        if self.pack_for_storage && self.open_storage.is_none() {
            self.set_inventory_visible(false);
        }
        self.refresh_ui();
        if abroad && self.world.abroad().is_none() {
            self.close_region();
        }
        self.refresh_country();
        if let Some((to, place)) = over_the_edge {
            self.change_ground(|world, shelf| {
                dungeon_core::wild::cross(world, to, place, shelf, &mut |_| {})
            });
        }
        if let Some(trouble) = stand {
            self.close_region();
            self.change_ground(|world, shelf| {
                dungeon_core::wild::take_stand(world, trouble, shelf, &mut |_| {})
            });
        }
        if self.world.in_the_wild().is_some() && self.world.at_camp() {
            self.settle_home();
            self.refresh_ui();
        }
    }

    fn talk_to_ghost(&mut self) {
        if let Some(topic) = self.world.ghost_topic() {
            self.audio.play("whisper");
            self.open_dialogue(topic, None);
        }
    }

    fn dialogue_open(&self) -> bool {
        self.dialogue.as_ref().is_some_and(|d| d.is_visible())
    }

    fn perform_recorded(&mut self, action: Action) -> Vec<Event> {
        if let Some(replay) = &mut self.replay {
            replay.actions.push(action);
        }
        self.world.perform(action)
    }

    fn advance_visitors(&mut self, delta: f32) {
        let guide = self.playing && self.world.guide_waiting();
        let guard = self.playing && !guide && self.world.guard_waiting();
        if !guide {
            self.approach = Default::default();
        }
        // The journal entry is made as the guard speaks. Keep his figure
        // in place until the conversation closes.
        if !guard && (!self.playing || !self.dialogue_open()) {
            self.guard = Default::default();
        }
        // A game put down in the middle of the king's visit, or one that
        // ended before he rode out, finds him still at his fire.
        let king = self.playing && self.world.audience_waiting();
        if !guide && !guard && !king {
            return;
        }
        if self.any_panel_open()
            || self.region_open()
            || self.options_open()
            || self.world.task().is_some()
            || self.world.walk().is_some()
            || self.world.panicking() > 0
            || self.world.silver_question().is_some()
            || self.context_open()
            || !self.choices.is_empty()
            || !self.choice_groups.is_empty()
        {
            return;
        }
        if king {
            if !self.dialogue_open() && !self.ending_open() {
                self.open_audience();
            }
        } else if guide && self.approach.tick(&self.world, delta, false) {
            self.open_dialogue(dungeon_core::dialogue::Topic::GuideOffer, None);
        } else if guard && self.guard.tick(&self.world, delta, true) {
            self.open_dialogue(dungeon_core::dialogue::Topic::Summons, None);
        }
    }

    fn review_lessons(&mut self) {
        if let Some(topic) = self.world.review_lessons() {
            self.open_dialogue(topic, None);
        }
    }

    fn open_dialogue(
        &mut self,
        topic: dungeon_core::dialogue::Topic,
        roll: Option<dungeon_core::CheckResult>,
    ) {
        let Some((page, first)) = self.world.opening_dialogue(&topic) else {
            self.close_dialogue();
            return;
        };
        if let Some(action) = first {
            self.perform_recorded(action);
        }
        if !self.dialogue_open() {
            self.set_inventory_visible(false);
            self.close_camp();
            self.close_trade();
            if let Some(sheet) = &mut self.sheet_panel {
                sheet.set_visible(false);
            }
            self.audio.play("ui_open");
        }
        if let Some(log) = &mut self.log_label {
            log.set_visible(false);
        }
        if let Some(ui) = &mut self.dialogue {
            let cart = matches!(topic, dungeon_core::dialogue::Topic::Cart(_));
            ui.bind_mut().show(page, roll, cart);
            ui.set_visible(true);
        }
    }

    fn close_dialogue(&mut self) {
        if let Some(ui) = &mut self.dialogue {
            ui.set_visible(false);
        }
        if let Some(log) = &mut self.log_label {
            log.set_visible(true);
        }
        self.audio.play("ui_close");
    }

    fn dialogue_key(&mut self, key: Key, echo: bool) {
        use godot::obj::EngineEnum;
        let Some(ui) = &mut self.dialogue else { return };
        match key {
            Key::UP => ui.bind_mut().cycle(-1),
            Key::DOWN => ui.bind_mut().cycle(1),
            _ if echo => (),
            Key::ESCAPE if self.world.silver_question().is_some() || self.world.road_waits() => (),
            Key::ESCAPE => {
                let leave = ui.bind().leave_index();
                if let Some(i) = leave {
                    self.choose_reply(i);
                } else {
                    self.close_dialogue();
                }
            }
            Key::ENTER | Key::KP_ENTER | Key::SPACE => self.choose_reply(-1),
            _ => {
                for one in [Key::KEY_1, Key::KP_1] {
                    let index = key.ord() - one.ord();
                    if (0..9).contains(&index) {
                        self.choose_reply(index);
                        return;
                    }
                }
            }
        }
    }

    /// The trader whose list is open.
    fn dealing(&self) -> Option<Trader> {
        self.camp
            .as_ref()
            .filter(|c| c.is_visible())
            .and_then(|c| c.bind().trader())
    }

    /// Whether the list on the screen is what can be said to a gang.
    fn parleying(&self) -> bool {
        self.camp
            .as_ref()
            .is_some_and(|c| c.is_visible() && c.bind().talking())
    }

    /// A gang has hailed the looter: what can be said to it.
    fn open_parley(&mut self) {
        if let Some(camp) = &mut self.camp {
            camp.bind_mut().show(
                None,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            );
            camp.set_visible(true);
        }
        self.refresh_parley();
    }

    /// Brings the list in line with how things stand with the gang. It
    /// closes when there is nobody left to talk to.
    fn refresh_parley(&mut self) {
        if self.ordering {
            self.refresh_orders();
            return;
        }
        if self.riting {
            self.refresh_rites();
            return;
        }
        if self.journaling {
            self.refresh_journal();
            return;
        }
        if self.crafting {
            self.refresh_making();
            return;
        }
        let view = self
            .world
            .parley()
            .filter(|_| self.playing && self.world.death().is_none());
        let Some(view) = view else {
            self.close_camp();
            return;
        };
        let rows: Vec<camp_ui::Row> = self
            .world
            .parley_offers()
            .into_iter()
            .map(|o| camp_ui::Row {
                label: o.label,
                price: String::new(),
                note: o.note,
                live: o.live,
                pays: false,
                act: Action::Parley(o.approach),
            })
            .collect();
        if let Some(ui) = &mut self.camp {
            ui.bind_mut()
                .show(None, view.title, view.means, view.about, rows);
        }
    }

    /// Z: the rites the looter knows and the scrolls they could study.
    fn open_rites(&mut self) {
        self.ritual_kit = false;
        if let Some(camp) = &mut self.camp {
            camp.bind_mut().show(
                None,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            );
            camp.set_visible(true);
        }
        self.riting = true;
        self.refresh_rites();
    }

    fn refresh_rites(&mut self) {
        let mut menu = if self.qa_old_rites {
            self.world.legacy_magic_rows()
        } else if self.ritual_kit {
            self.world.ritual_kit_rows()
        } else {
            self.world.magic_rows()
        };
        if menu.is_empty() && !self.qa_old_rites {
            self.ritual_kit = !self.ritual_kit;
            menu = if self.ritual_kit {
                self.world.ritual_kit_rows()
            } else {
                self.world.magic_rows()
            };
        }
        let rows: Vec<camp_ui::Row> = menu
            .into_iter()
            .map(|r| camp_ui::Row {
                label: r.label,
                price: r.price,
                note: r.note,
                live: r.live,
                pays: false,
                act: r.act,
            })
            .collect();
        if rows.is_empty() || !self.playing || self.world.death().is_some() {
            if rows.is_empty() {
                self.log(spells::line("empty"));
            }
            self.close_camp();
            return;
        }
        let means = dungeon_core::spells::School::ALL
            .into_iter()
            .map(|s| format!("{} {}", s.name(), self.world.school_rating(s)))
            .collect::<Vec<_>>()
            .join("   ·   ");
        let details = if self.ritual_kit {
            let funds = if self.world.at_camp() {
                self.world.funds()
            } else {
                self.world.purse()
            };
            spells::line("ritual_ui_silver").replace("{n}", &dungeon_core::camp::silver(funds))
        } else {
            spells::line("summary").replace("{marks}", &self.world.sorcerer_marks().to_string())
        };
        let recipes = rows
            .iter()
            .map(|row| match row.act {
                Action::Ritual(RitualAction::Prepare(rite, attr, _)) => {
                    self.world.ritual_details(rite, attr)
                }
                _ => Vec::new(),
            })
            .collect();
        if let Some(ui) = &mut self.camp {
            let mut list = ui.bind_mut();
            list.show(
                None,
                spells::line("title").to_string(),
                means,
                details,
                rows,
            );
            list.show_book(self.ritual_kit, recipes);
        }
    }

    /// The cursor and an optional first tile are only a preview. No action
    /// reaches the simulation until the last selection is confirmed.
    fn confirm_aim(&mut self, tile: GridPos) {
        let Some((act, _, first)) = self.aim.take() else {
            return;
        };
        let action = match act {
            Action::Spell(s, mut a, scroll) => {
                if s == spells::Spell::Telekinesis && a.option == 1 && first.is_none() {
                    self.aim = Some((act, tile, Some(tile)));
                    self.log(spells::line("second"));
                    return;
                }
                a.at = first.unwrap_or(tile);
                a.to = first.map(|_| tile);
                Action::Spell(s, a, scroll)
            }
            Action::Liquid(cmd) => Action::Liquid(cmd.aimed(tile)),
            Action::Undead(cmd) => Action::Undead(cmd.aimed(tile)),
            Action::Potion(cmd) => Action::Potion(cmd.aimed(tile)),
            _ => return,
        };
        self.act(action);
    }

    fn draw_aim(&self, c: &mut Gd<CanvasItem>) {
        let Some((act, cursor, first)) = self.aim else {
            return;
        };
        let mut area = vec![cursor];
        let mut valid = true;
        if let Action::Liquid(dungeon_core::liquids::LiquidAction::Throw(id, _)) = act {
            valid = self.world.can_throw_amphora(cursor);
            if valid && self.world.amphora_contents(id).is_some() {
                area = self.world.splash_cells(cursor);
            }
        } else if let Action::Potion(cmd) = act {
            valid = self.world.can_throw_vessel(cmd.item(), cursor);
            // A clatter pot is only heard. A vessel splashes.
            if valid && self.world.item(cmd.item()).contents().is_some() {
                area = self.world.splash_cells(cursor);
            }
        } else if let Action::Spell(s, mut a, _) = act {
            a.at = first.unwrap_or(cursor);
            a.to = first.map(|_| cursor);
            let selecting = s == spells::Spell::Telekinesis && a.option == 1 && first.is_none();
            valid = if selecting {
                self.world.is_visible(cursor)
                    && self.world.player().pos.distance(cursor) <= s.def().range
            } else {
                self.world.spell_target(s, a).is_ok()
            };
            if valid {
                area = self.world.spell_area(s, a);
            }
        }
        let rect = |p: GridPos| {
            Rect2::new(
                Vector2::new(p.x as f32, p.y as f32) * TILE,
                Vector2::splat(TILE),
            )
        };
        let color = if valid {
            Color::from_rgba8(101, 221, 242, 80)
        } else {
            Color::from_rgba8(232, 80, 54, 102)
        };
        for p in area {
            if self.world.is_visible(p) {
                c.draw_rect(rect(p), color);
            }
        }
        c.draw_rect_ex(
            rect(cursor),
            if valid {
                Color::from_rgb(0.94, 0.87, 0.56)
            } else {
                Color::from_rgb(1., 0.4, 0.28)
            },
        )
        .filled(false)
        .width(2.)
        .done();
    }

    /// U: the pieces of the story the looter has read.
    fn open_journal(&mut self) {
        self.leads_page = self.world.leads().iter().any(|l| l.open);
        if self.world.journal().is_empty() && self.world.leads().is_empty() {
            self.log("Your journal is empty. What is cut in stone or sealed in clay down here would fill it.");
            return;
        }
        self.audio.play("page_turn");
        if let Some(camp) = &mut self.camp {
            camp.bind_mut().show(
                None,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            );
            camp.set_visible(true);
        }
        self.journaling = true;
        self.refresh_journal();
    }

    fn refresh_journal(&mut self) {
        if self.leads_page {
            let leads = self.world.leads();
            if let Some(ui) = &mut self.camp {
                ui.bind_mut().show_leads(LeadsPage { leads });
            }
            return;
        }
        let pieces = self.world.journal().len();
        let pages: Vec<(String, String)> = self
            .world
            .creature_pages()
            .into_iter()
            .map(|(title, words)| (format!("Creature: {title}"), words))
            .collect();
        let creatures = pages.len();
        let rows: Vec<camp_ui::Row> = self
            .world
            .journal()
            .into_iter()
            .chain(pages)
            .map(|(title, words)| camp_ui::Row {
                label: title,
                price: String::new(),
                note: words,
                live: false,
                pays: false,
                act: Action::Wait,
            })
            .collect();
        if !self.playing || rows.is_empty() && self.world.leads().is_empty() {
            self.close_camp();
            return;
        }
        let means = format!(
            "{} read, {} of creatures. Of the Wyrm's true name you have: {}",
            match pieces {
                1 => "1 piece".to_string(),
                n => format!("{n} pieces"),
            },
            match creatures {
                1 => "1 page".to_string(),
                n => format!("{n} pages"),
            },
            self.world.wyrm_name()
        );
        let threads = self.world.threads_summary();
        if let Some(ui) = &mut self.camp {
            ui.bind_mut().show_read(means, threads, rows);
        }
    }

    /// B: what can be gathered here, used from the pack, and made.
    fn open_making(&mut self) {
        if let Some(camp) = &mut self.camp {
            camp.bind_mut().show(
                None,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            );
            camp.set_visible(true);
        }
        self.crafting = true;
        self.refresh_making();
    }

    fn refresh_making(&mut self) {
        let rows: Vec<camp_ui::Row> = self
            .world
            .making_rows()
            .into_iter()
            .map(|r| camp_ui::Row {
                label: r.label,
                price: r.price,
                note: r.note,
                live: r.live,
                pays: false,
                act: r.act,
            })
            .collect();
        if rows.is_empty() || !self.playing || self.world.death().is_some() {
            self.close_camp();
            return;
        }
        let means = if self.world.at_camp() {
            "At camp a batch takes the evening. Failure wastes what went in.".to_string()
        } else {
            "Out here brews and poisons want a flame beside them. Failure wastes what went in."
                .to_string()
        };
        if let Some(ui) = &mut self.camp {
            ui.bind_mut().show(
                None,
                "Gathering and making".to_string(),
                means,
                String::new(),
                rows,
            );
        }
    }

    /// O: what can be told to the hired hands in earshot.
    fn open_orders(&mut self) {
        if self.world.order_rows().is_empty() {
            self.log("There is nobody in earshot to tell.");
            return;
        }
        if let Some(camp) = &mut self.camp {
            camp.bind_mut().show(
                None,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            );
            camp.set_visible(true);
        }
        self.ordering = true;
        self.refresh_orders();
    }

    /// Brings the orders in line with who is in earshot and what they
    /// are doing. The list closes when nobody is.
    fn refresh_orders(&mut self) {
        let rows: Vec<camp_ui::Row> = self
            .world
            .order_rows()
            .into_iter()
            .map(|o| camp_ui::Row {
                label: o.label,
                price: String::new(),
                note: o.note,
                live: o.live,
                pays: false,
                act: Action::Order(o.hand, o.order),
            })
            .collect();
        if rows.is_empty() || !self.playing || self.world.death().is_some() {
            self.close_camp();
            return;
        }
        let out = self.world.hands_out().len();
        let means = format!(
            "{out} in your pay, of {} you could keep. An order is two turns.",
            self.world.hire_limit()
        );
        if let Some(ui) = &mut self.camp {
            ui.bind_mut().show(
                None,
                "Your hired hands".to_string(),
                means,
                String::new(),
                rows,
            );
        }
    }

    fn open_camp(&mut self, trader: Trader) {
        if let Some(camp) = &mut self.camp {
            camp.bind_mut().show(
                Some(trader),
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            );
            camp.set_visible(true);
        }
        self.refresh_camp();
    }

    fn close_camp(&mut self) {
        self.ordering = false;
        self.riting = false;
        self.ritual_kit = false;
        self.journaling = false;
        self.crafting = false;
        if let Some(camp) = &mut self.camp {
            if camp.is_visible() {
                camp.set_visible(false);
                camp.bind_mut().close();
            }
        }
    }

    /// Brings the open list in line with the world: prices, what is
    /// carried, what the silver comes to. Walking off closes it.
    fn refresh_camp(&mut self) {
        if self.parleying() {
            self.refresh_parley();
            return;
        }
        let Some(trader) = self.dealing() else {
            return;
        };
        let near = self.world.person_in_reach(trader);
        if !near || !self.playing || self.world.death().is_some() {
            self.close_camp();
            return;
        }
        let silver = dungeon_core::camp::silver;
        let mut rows: Vec<camp_ui::Row> = self
            .world
            .offers(trader)
            .into_iter()
            .map(|o| camp_ui::Row {
                label: o.label,
                price: match o.price {
                    Some(p) => format!("{} silver", silver(p)),
                    None => String::new(),
                },
                note: o.note,
                live: o.live,
                pays: false,
                act: Action::Deal(o.deal),
            })
            .collect();
        // What is worn or in hand comes last and says so, so that it is
        // not sold by a slip.
        let mut bids = self.world.bids(trader);
        let worn = |world: &World, id: dungeon_core::ItemId| {
            matches!(
                world.item(id).location,
                dungeon_core::ItemLocation::Equipped(_)
            )
        };
        bids.sort_by_key(|(id, _, _)| worn(&self.world, *id));
        for (id, price, why) in bids {
            rows.push(camp_ui::Row {
                label: format!(
                    "Sell the {}{}",
                    self.world.item(id).display_name(),
                    if worn(&self.world, id) {
                        " (worn or in hand)"
                    } else {
                        ""
                    }
                ),
                price: format!("pays {}", silver(price)),
                note: why,
                live: true,
                pays: true,
                act: Action::Deal(dungeon_core::Deal::Sell(trader, id)),
            });
        }
        let person = trader.person();
        let camp = self.world.camp();
        let mut means = format!("Your purse: {} silver", silver(self.world.purse()));
        if camp.banked > 0 {
            means += &format!("   With the fence: {}", silver(camp.banked));
        }
        if camp.debt > 0 {
            means += &format!("   Owed to the keeper: {}", camp.debt);
        }
        let title = match trader {
            dungeon_core::camp::Trader::Patron => self.world.patron_name(),
            _ => person.name.clone(),
        };
        let place = person.place.clone();
        let counter = self.world.trades_goods(trader);
        let quiet = self.world.idle_line(trader);
        if let Some(ui) = &mut self.camp {
            ui.bind_mut().counter = counter;
            ui.bind_mut().quiet = quiet;
            ui.bind_mut().show(Some(trader), title, place, means, rows);
        }
    }

    /// The trader whose counter is open, if one is.
    fn trading(&self) -> Option<Trader> {
        self.trade
            .as_ref()
            .filter(|t| t.is_visible())
            .and_then(|t| t.bind().trader())
    }

    fn open_trade(&mut self, trader: Trader) {
        self.close_camp();
        if let Some(trade) = &mut self.trade {
            trade.bind_mut().open(trader);
            trade.set_visible(true);
        }
        self.refresh_trade();
    }

    fn close_trade(&mut self) {
        if let Some(trade) = &mut self.trade {
            if trade.is_visible() {
                trade.set_visible(false);
                trade.bind_mut().close();
            }
        }
    }

    /// Keeps the counter in line with the world; walking off closes it.
    fn refresh_trade(&mut self) {
        let Some(trader) = self.trading() else {
            return;
        };
        if !self.world.person_in_reach(trader) || !self.playing || self.world.death().is_some() {
            self.close_trade();
            return;
        }
        if let Some(trade) = &mut self.trade {
            trade.bind_mut().tidy(&self.world);
        }
    }

    /// Everything on the counter changes hands: what is sold first, so
    /// its silver pays for the rest, then the goods in the order chosen.
    /// Whether anything changed hands.
    fn strike_trade(&mut self) -> bool {
        let (Some(trader), Some(trade)) = (self.trading(), self.trade.clone()) else {
            return false;
        };
        let (buys, sells) = {
            let t = trade.bind();
            (t.buys.clone(), t.sells.clone())
        };
        if buys.is_empty() && sells.is_empty() {
            return false;
        }
        let r = self.world.reckon(trader, &buys, &sells);
        if !r.covered {
            if let Some(trade) = &mut self.trade {
                trade.bind_mut().note =
                    "That comes to more than your purse and what you are selling.".to_string();
                trade.queue_redraw();
            }
            return false;
        }
        for id in sells {
            if self.world.bid(trader, id).is_some() {
                self.act(Action::Deal(dungeon_core::Deal::Sell(trader, id)));
            }
        }
        for deal in buys {
            let before = self.world.funds();
            self.act(Action::Deal(deal));
            if self.world.funds() >= before {
                break;
            }
        }
        if let Some(trade) = &mut self.trade {
            trade.bind_mut().clear();
        }
        self.refresh_ui();
        true
    }

    /// Keys while a trader's counter is open.
    fn trade_key(&mut self, key: Key, echo: bool) {
        if echo {
            return;
        }
        match key {
            Key::ENTER | Key::KP_ENTER | Key::SPACE => {
                self.strike_trade();
            }
            Key::BACKSPACE | Key::DELETE => {
                if let Some(trade) = &mut self.trade {
                    trade.bind_mut().clear();
                }
            }
            Key::TAB => {
                if let Some(trader) = self.trading() {
                    self.close_trade();
                    self.open_camp(trader);
                }
            }
            Key::ESCAPE | Key::X => {
                self.audio.play("ui_close");
                self.close_trade();
            }
            Key::C => self.toggle_sheet(),
            _ => {}
        }
    }

    /// Keys while a trader's list is open.
    fn camp_key(&mut self, key: Key, echo: bool) {
        let Some(mut camp) = self.camp.clone() else {
            return;
        };
        match key {
            Key::UP | Key::KP_8 => camp.bind_mut().cycle(-1),
            Key::DOWN | Key::KP_2 => camp.bind_mut().cycle(1),
            Key::PAGEUP | Key::KP_9 => camp.bind_mut().cycle(-10),
            Key::PAGEDOWN | Key::KP_3 => camp.bind_mut().cycle(10),
            Key::ENTER | Key::KP_ENTER | Key::SPACE if !echo => self.camp_deal_now(),
            Key::ESCAPE | Key::X if !echo && self.riting && camp.bind().confirming_rite() => {
                camp.bind_mut().decline_rite();
            }
            Key::ESCAPE | Key::X
                if !echo && self.ritual_kit && !self.world.magic_rows().is_empty() =>
            {
                self.switch_ritual_kit()
            }
            Key::ESCAPE | Key::X if !echo => {
                self.audio.play("ui_close");
                self.close_camp();
            }
            Key::TAB if !echo && self.riting => self.switch_ritual_kit(),
            Key::TAB if !echo && self.journaling => self.turn_journal(),
            Key::U if !echo && self.journaling => {
                self.audio.play("ui_close");
                self.close_camp();
            }
            Key::TAB if !echo => {
                if let Some(trader) = self.dealing().filter(|t| self.world.trades_goods(*t)) {
                    self.close_camp();
                    self.open_trade(trader);
                }
            }
            Key::C if !echo => self.toggle_sheet(),
            _ => {}
        }
    }

    fn codex_open(&self) -> bool {
        self.codex.as_ref().is_some_and(|c| c.is_visible())
    }

    fn open_codex(&mut self) {
        self.audio.play("page_turn");
        if let Some(codex) = &mut self.codex {
            codex.bind_mut().open();
        }
    }

    /// A floor of a sunk tomb: its name, and how far down it is.
    fn sunk_name(&self, level: usize) -> String {
        let tomb = self.world.sunk_here().expect("a sunk tomb");
        dungeon_core::engines::floor_name(&tomb.words().name, level - 1)
    }

    /// What the map of the country calls the open ground in hand.
    fn wild_name(&self) -> Option<String> {
        let h = self.world.in_the_wild()?;
        if let Some((_, tomb, _)) = self.world.tombs_known().into_iter().find(|t| t.0 == h) {
            return Some(tomb.words().name.clone());
        }
        let marks = self.world.landmarks_known();
        if let Some((_, place, _)) = marks.into_iter().find(|t| t.0 == h) {
            return Some(place.words().name.clone());
        }
        if let Some(house) = self.world.delve_here() {
            return Some(house.words().name.clone());
        }
        let homes = self.world.homes_known();
        if let Some((_, home, _)) = homes.into_iter().find(|t| t.0 == h) {
            return Some(crate::inventory_ui::capitalised(home.words().place.clone()));
        }
        let ground = dungeon_core::country::map().ground(h);
        let (name, _) = dungeon_core::country::words().ground.get(&ground.key)?;
        Some(name.clone())
    }

    fn region_open(&self) -> bool {
        self.region_map.as_ref().is_some_and(|m| m.is_visible())
    }

    /// What the map of the country shows.
    fn region_data(&self) -> RegionData {
        let m = dungeon_core::country::map();
        let here = self.world.country_here();
        let abroad = self.world.abroad().is_some();
        let mut spots = Vec::new();
        for (n, slot) in self
            .world
            .region()
            .iter()
            .flat_map(|r| r.slots.iter().enumerate())
        {
            let region = self.world.region().expect("it has slots");
            let in_hand = n == region.here;
            // The first twelve have a drawing each, the lands beyond one
            // for each kind.
            let mark = if n < dungeon_core::region::rules().fields() {
                n + 1
            } else {
                match slot.profile.as_str() {
                    "cairn_scatter" => 13,
                    "barrow_field" => 14,
                    "deep_field" => 16,
                    _ => 15,
                }
            };
            spots.push(Spot {
                slot: n,
                name: slot.name.clone(),
                at: m.field(n),
                mark,
                deep: slot.profile == "deep_field",
                known: slot.known,
                visited: slot.visited,
                here: in_hand,
                kind: format!("{}, {}", slot.kind(), slot.ring_name()),
                note: if in_hand {
                    "The camp's trail leads there now, and what you left there is as you left it."
                        .to_string()
                } else if slot.visited {
                    "You have dug there. The dead and the other gangs have had it to themselves since."
                        .to_string()
                } else {
                    format!("Nobody you know has been there. {}", region.lie(n).line)
                },
            });
        }
        let held = if abroad || self.world.by_signpost() {
            String::new()
        } else {
            "Set out from the signpost on the south side of camp.".to_string()
        };
        let looter = self.world.player();
        let mut stats = vec![
            dungeon_core::road::clock(self.world.turn()),
            format!("{} silver", dungeon_core::camp::silver(self.world.purse())),
        ];
        if looter.health.penalty() > 0 {
            stats.push("wounded".to_string());
        }
        stats.extend(self.world.riding_line());
        RegionData {
            here,
            abroad,
            camp: if self
                .world
                .after()
                .is_some_and(|a| a.key() == "last_of_the_line")
            {
                "The town".to_string()
            } else {
                "The camp".to_string()
            },
            seen: m.hexes().map(|h| self.world.country_seen(h)).collect(),
            spots,
            cairns: self.world.cairns_known().into_iter().collect(),
            tombs: self.world.tombs_known(),
            fenced: self.world.palisade().0 == self.world.palisade().1,
            landmarks: self.world.landmarks_known(),
            houses: self.world.delves_known(),
            homes: self.world.homes_known(),
            herbs: (abroad && self.world.herbs_here()).then(|| {
                let w = dungeon_core::wayside::words();
                let time = dungeon_core::road::duration(dungeon_core::wayside::forage_turns());
                (
                    w.forage.replace("{duration}", &time),
                    self.world.cannot_forage().is_none(),
                )
            }),
            finds: dungeon_core::country::map()
                .hexes()
                .map(|h| (h, self.world.found_on(h)))
                .filter(|(_, line)| !line.is_empty())
                .collect(),
            ground: dungeon_core::wild::cannot_enter(&self.world).is_none(),
            held,
            stats: stats.join("    "),
            phase: dungeon_core::light::day_phase(self.world.turn()),
            pace: m.hexes().map(|h| self.world.hex_percent(h)).collect(),
            beasts: !self.world.beasts().is_empty(),
            face: figure::of_player(&self.world),
            after: self.world.after().map(|a| a.key()),
            after_title: self.world.ending_sheet().map_or(String::new(), |s| s.title),
        }
    }

    /// Unrolls the map of the barrow country.
    fn open_region(&mut self) {
        if self.world.region().is_none() {
            return;
        }
        self.set_inventory_visible(false);
        self.close_camp();
        self.close_map();
        let data = self.region_data();
        if let Some(map) = &mut self.region_map {
            map.bind_mut().show(data);
            map.set_visible(true);
        }
        self.audio.play("ui_open");
        if self.world.guide_map_lesson_due() {
            self.act(Action::AnswerGuide(
                dungeon_core::tutorial::Choice::StudyMap,
            ));
        }
    }

    fn close_region(&mut self) {
        if let Some(map) = &mut self.region_map {
            if map.is_visible() {
                map.set_visible(false);
                self.audio.play("ui_close");
            }
        }
    }

    fn region_key(&mut self, key: Key, echo: bool) {
        let Some(mut map) = self.region_map.clone() else {
            return;
        };
        let abroad = self.world.abroad().is_some();
        if map.bind().walking() {
            if !echo {
                map.bind_mut().stop();
            }
            return;
        }
        match key {
            Key::TAB => map.bind_mut().cycle(1),
            Key::BACKTAB => map.bind_mut().cycle(-1),
            Key::RIGHT | Key::DOWN | Key::LEFT | Key::UP => map.bind_mut().step(key),
            Key::KP_6 | Key::KP_2 | Key::KP_4 | Key::KP_8 => map.bind_mut().step(key),
            Key::KP_ADD | Key::EQUAL | Key::PLUS => map.bind_mut().zoom_by(1),
            Key::KP_SUBTRACT | Key::MINUS => map.bind_mut().zoom_by(-1),
            Key::ENTER | Key::KP_ENTER if !echo => self.region_walk(),
            Key::R if !echo => self.country_rest(),
            Key::N if !echo && abroad && !self.world.beasts().is_empty() => {
                self.act(self.world.mount_key());
                self.refresh_country();
            }
            Key::G if !echo => self.country_forage(),
            Key::M if !echo && abroad => map.bind_mut().whole_map(),
            Key::ESCAPE | Key::F10 if !echo && abroad => self.open_menu(String::new()),
            Key::M | Key::ESCAPE if !echo => self.close_region(),
            _ if !echo && self.settings.translate(key) == Some(Key::F4) => self.review_lessons(),
            _ => {}
        }
    }

    /// Walks from the camp to another field of the region: the field
    /// left goes into a file of its own, the next is read from its file
    /// or made, and the looter is set down at its trailhead.
    fn walk_to_field(&mut self, to: usize) {
        let abroad = self.world.abroad().is_some();
        let why = self.world.cannot_leave(to).or_else(|| {
            (!abroad && !self.world.by_signpost())
                .then(|| "The ways start at the signpost.".to_string())
        });
        if let Some(why) = why {
            self.log(&why);
            self.refresh_ui();
            return;
        }
        // What is on disk is the camp as it stands, should the walk fail.
        self.save_now();
        let mut shelf = dungeon_core::save::FieldShelf::new(self.save_dir());
        let moved = dungeon_core::region::move_field(&mut self.world, to, &mut shelf, &mut |_| {});
        let events = match moved {
            Ok(events) => events,
            Err(why) => {
                self.log(&format!("You turn back: {why}"));
                self.refresh_ui();
                return;
            }
        };
        self.close_region();
        self.clear_the_ground();
        self.target = None;
        self.open_storage = None;
        self.choices.clear();
        self.choice_groups.clear();
        self.messages.clear();
        // A record of the session starts again from the new field.
        self.replay = cfg!(debug_assertions).then(|| dungeon_core::save::Replay::new(&self.world));
        for event in events {
            match event {
                Event::Message(text) => self.log(&text),
                Event::Dialogue(topic) => self.open_dialogue(topic, None),
                _ => {}
            }
        }
        self.save_now();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
        self.audio.play("ui_close");
        self.refresh_ui();
    }

    /// Goes down from the map of the country onto the hexagon the looter
    /// stands on.
    fn onto_the_ground(&mut self) {
        self.change_ground(|world, shelf| dungeon_core::wild::enter(world, shelf, &mut |_| {}));
    }

    /// Back to the map of the country. The first field stays in hand.
    fn back_to_country(&mut self) {
        if self.world.on_first_cairns() {
            self.act(Action::LeaveCairns);
        } else {
            self.change_ground(|world, shelf| dungeon_core::wild::to_map(world, shelf));
        }
    }

    /// Puts the ground in hand away and takes up another, as one of the
    /// moves of the open country has it.
    fn change_ground(
        &mut self,
        go: impl FnOnce(&mut World, &mut dungeon_core::save::FieldShelf) -> Result<Vec<Event>, String>,
    ) {
        let before = self.world.in_the_wild();
        let mut shelf = dungeon_core::save::FieldShelf::new(self.save_dir());
        let events = match go(&mut self.world, &mut shelf) {
            Ok(events) => events,
            Err(why) => {
                self.log(&why);
                self.refresh_ui();
                return;
            }
        };
        if self.world.in_the_wild() != before {
            self.new_ground();
        }
        let aftermath = self.world.aftermath(&events);
        let mut talk = None;
        for event in events {
            match event {
                Event::Message(text) => self.log(&text),
                Event::Dialogue(topic) => talk = Some(topic),
                Event::Travelled { .. } => {
                    self.close_camp();
                    let target = self.player_pixel_center();
                    if let Some(camera) = &mut self.camera {
                        camera.set_position(target);
                        camera.reset_smoothing();
                    }
                }
                Event::Died(_) => self.show_death(aftermath.as_ref()),
                _ => {}
            }
        }
        self.save_now();
        self.refresh_ui();
        self.refresh_country();
        if let Some(topic) = talk {
            self.open_dialogue(topic, None);
        }
    }

    /// The world in hand is another piece of ground: nothing drawn of the
    /// last one holds, nor anything that pointed into it.
    fn new_ground(&mut self) {
        self.close_region();
        self.close_map();
        self.clear_the_ground();
        self.target = None;
        self.hover = None;
        self.open_storage = None;
        self.choices.clear();
        self.choice_groups.clear();
        // A record of the session starts again from here.
        self.replay = cfg!(debug_assertions).then(|| dungeon_core::save::Replay::new(&self.world));
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
    }

    /// Whoever wakes in the camp after the open country is in the camp of
    /// the field in hand again.
    fn settle_home(&mut self) {
        let mut shelf = dungeon_core::save::FieldShelf::new(self.save_dir());
        match dungeon_core::wild::settle_home(&mut self.world, &mut shelf) {
            Ok(true) => {
                self.new_ground();
                self.save_now();
            }
            Ok(false) => {}
            Err(why) => self.log(&why),
        }
    }

    fn map_open(&self) -> bool {
        self.map.as_ref().is_some_and(|m| m.is_visible())
    }

    /// The colour of a tile on the map.
    fn map_colour(&self, pos: GridPos) -> [u8; 4] {
        use dungeon_core::Tile;
        let Some(cell) = self.world.levels[pos.level].cell(pos.x, pos.y) else {
            return [0, 0, 0, 0];
        };
        if !self.world.is_remembered(pos) || cell.tile == Tile::Void {
            return [0, 0, 0, 0];
        }
        // What stands there says more than the floor under it.
        let mut thing: Option<[u8; 3]> = None;
        for s in &cell.structures {
            let st = self.world.structure(*s);
            if st.hidden {
                continue;
            }
            thing = match st.kind {
                StructureKind::Door | StructureKind::SecretDoor => Some([176, 124, 64]),
                StructureKind::Rubble | StructureKind::BrickedWall => Some([128, 104, 84]),
                StructureKind::Portcullis => Some([150, 150, 160]),
                StructureKind::Building(_) | StructureKind::BuildingPart => Some([126, 96, 62]),
                _ => thing,
            };
        }
        // Each district has its own stone.
        let stone: [u8; 3] =
            self.world
                .district_at(pos)
                .map_or([92, 88, 84], |d| match d.theme().id.as_str() {
                    "ossuary_galleries" => [112, 106, 92],
                    "kin_vaults" => [104, 92, 84],
                    "keepers_quarters" => [96, 100, 88],
                    "drowned_halls" => [72, 96, 104],
                    "warriors_rest" => [108, 88, 80],
                    "old_diggings" => [104, 90, 66],
                    "shrine" => [112, 100, 116],
                    "kings_row" => [120, 108, 76],
                    _ => [92, 88, 84],
                });
        let rgb: [u8; 3] = thing.unwrap_or(match crate::crypt::visible_tile(&self.world, cell) {
            Tile::Grass { .. } => crate::hud_ui::moor_colour(&self.world, pos),
            Tile::Path | Tile::Boards { .. } => [132, 112, 78],
            Tile::Bog { .. } => [52, 66, 52],
            Tile::Water { deep: false } => [58, 96, 122],
            Tile::Water { deep: true } => [34, 60, 96],
            Tile::Mound(piece) if piece == dungeon_core::tile::MOUND_ENTRANCE => [30, 24, 20],
            Tile::Mound(_) => crate::hud_ui::hill_colour(&self.world, pos),
            Tile::Wall(_) => [stone[0] / 3, stone[1] / 3, stone[2] / 3],
            Tile::Pillar => [stone[0] / 2, stone[1] / 2, stone[2] / 2],
            Tile::EarthFloor => [96, 78, 58],
            tree @ (Tile::Tree { .. } | Tile::Crag { .. }) => {
                crate::hud_ui::growth_colour(tree).unwrap_or_default()
            }
            Tile::StairsDown | Tile::StairsUp => [226, 190, 96],
            Tile::StoneFloor { .. } | Tile::Doorway => stone,
            Tile::Chasm => [16, 13, 20],
            Tile::Span { plank: true } => [146, 110, 70],
            Tile::Span { plank: false } => [198, 186, 160],
            Tile::Void => [0, 0, 0],
        });
        // What is in view now is brighter than what is remembered.
        let lift: u8 = if self.world.is_visible(pos) { 40 } else { 0 };
        [
            rgb[0].saturating_add(lift),
            rgb[1].saturating_add(lift),
            rgb[2].saturating_add(lift),
            255,
        ]
    }

    /// Everything the map shows of the level the looter is on.
    fn map_data(&self) -> MapData {
        use dungeon_core::Tile;
        let here = self.world.player().pos;
        let level = self.world.current_level();
        let (w, h) = (level.width, level.height);
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        let mut pins = Vec::new();
        let mut known: Option<(i32, i32, i32, i32)> = None;
        for y in 0..h {
            for x in 0..w {
                let pos = GridPos::new(here.level, x, y);
                pixels.extend_from_slice(&self.map_colour(pos));
                if !self.world.is_remembered(pos) {
                    continue;
                }
                known = Some(known.map_or((x, y, x, y), |k| {
                    (k.0.min(x), k.1.min(y), k.2.max(x), k.3.max(y))
                }));
                let Some(cell) = level.cell(x, y) else {
                    continue;
                };
                let kind = match cell.tile {
                    Tile::StairsDown => Some(PinKind::Down),
                    Tile::StairsUp => Some(PinKind::Up),
                    Tile::Mound(piece) if piece == dungeon_core::tile::MOUND_ENTRANCE => {
                        self.world.mound_at(pos).map(|(state, opened)| {
                            PinKind::Mound(match state {
                                MoundState::Open => 0,
                                MoundState::Sealed | MoundState::Buried if opened => 0,
                                MoundState::Sealed | MoundState::Buried => 1,
                                MoundState::Plundered => 2,
                                MoundState::Collapsed => 3,
                            })
                        })
                    }
                    _ => cell
                        .structures
                        .iter()
                        .map(|s| self.world.structure(*s))
                        .find(|st| {
                            !st.hidden
                                && matches!(
                                    st.kind,
                                    StructureKind::Shaft | StructureKind::ShaftFoot
                                )
                        })
                        .map(|_| PinKind::Shaft),
                };
                if let Some(kind) = kind {
                    let text = match kind {
                        PinKind::Down => "A stair down".to_string(),
                        PinKind::Up => "A stair up".to_string(),
                        PinKind::Shaft => "A shaft".to_string(),
                        PinKind::Mound(state) => {
                            let name = self
                                .world
                                .burial_label(pos)
                                .unwrap_or_else(|| "A mound".into());
                            let condition = match state {
                                0 => "open",
                                1 => "shut",
                                2 => "robbed",
                                _ => "fallen in",
                            };
                            format!("{name}, {condition}")
                        }
                        _ => unreachable!(),
                    };
                    pins.push(Pin {
                        cell: (x, y),
                        kind,
                        text,
                    });
                }
            }
        }
        for mark in self
            .world
            .marks()
            .iter()
            .filter(|m| m.pos.level == here.level)
        {
            pins.push(Pin {
                cell: (mark.pos.x, mark.pos.y),
                kind: if mark.chalk {
                    PinKind::Chalk
                } else {
                    PinKind::Note
                },
                text: if mark.text.is_empty() {
                    "your mark".to_string()
                } else {
                    mark.text.clone()
                },
            });
        }
        // What the diggers said, pinned where they said it was.
        if here.level == 0 && !self.world.at_camp() {
            for rumour in &self.world.camp().rumours {
                if let Some((at, _)) = self.world.mounds().get(rumour.mound) {
                    pins.push(Pin {
                        cell: (at.x, at.y),
                        kind: PinKind::Rumour,
                        text: rumour.text.clone(),
                    });
                }
            }
        }
        if here.level == 0 {
            if let Some((place, at)) = self.world.landmark_middle() {
                pins.push(Pin {
                    cell: (at.x, at.y),
                    kind: PinKind::Place,
                    text: place.words().name.clone(),
                });
            }
            for pin in self.world.lead_pins() {
                pins.push(Pin {
                    cell: (pin.at.x, pin.at.y),
                    kind: PinKind::Lead,
                    text: pin.text,
                });
            }
        }
        let mut names = Vec::new();
        if self.world.district_at(here).is_some() {
            for d in self.world.districts().iter().filter(|d| d.visited) {
                let mut name = d.name.clone();
                if let Some(first) = name.get_mut(0..1) {
                    first.make_ascii_uppercase();
                }
                names.push((
                    (
                        d.rect.0 as f32 + d.rect.2 as f32 / 2.0,
                        d.rect.1 as f32 + d.rect.3 as f32 / 2.0,
                    ),
                    name,
                ));
            }
        }
        if self.world.at_camp() {
            names.extend(self.world.camp_labels());
        }
        if self.world.village_ground() {
            names.extend(self.world.village_labels());
        }
        let title = if self.world.at_camp() {
            "The looters' camp".to_string()
        } else {
            if here.level == 0 {
                for walker in self.world.walkers() {
                    pins.push(Pin {
                        cell: (walker.pos.x, walker.pos.y),
                        kind: PinKind::Burglar,
                        text: self.world.walker_description(walker),
                    });
                }
            }
            match here.level {
                0 if self.world.village_ground() => dungeon_core::country::words().village.clone(),
                0 => self.wild_name().unwrap_or_else(|| "The moor".to_string()),
                n if self.world.is_crypt_level(n) => "Under the mounds".to_string(),
                n if self.world.sunk_here().is_some() => self.sunk_name(n),
                _ => "The maze".to_string(),
            }
        };
        MapData {
            width: w,
            height: h,
            known: known.filter(|_| here.level > 0 && !self.world.at_camp()),
            camp: self.world.at_camp(),
            village: self
                .world
                .village_ground()
                .then(|| dungeon_core::country::words().village.clone()),
            pixels,
            terrain: crate::map_ui::TerrainStrip::moor(&self.world, &self.art),
            title,
            looter: (here.x, here.y),
            names,
            pins,
        }
    }

    /// Unrolls the map of the level the looter is on.
    fn open_map(&mut self) {
        self.set_inventory_visible(false);
        self.close_camp();
        let data = self.map_data();
        if let Some(map) = &mut self.map {
            map.set_visible(true);
            map.bind_mut().show(data, true);
        }
        self.audio.play("ui_open");
    }

    fn close_map(&mut self) {
        if let Some(map) = &mut self.map {
            if map.is_visible() {
                map.set_visible(false);
                self.audio.play("ui_close");
            }
        }
    }

    fn show_chalking(&mut self) {
        if let Some(words) = &self.chalking {
            let line = format!("Chalk what? {words}_   (Enter: mark it, Esc: leave it)");
            // The question takes the place of its own last asking.
            if self
                .messages
                .last()
                .is_some_and(|m| m.starts_with("Chalk what?"))
            {
                self.messages.pop();
            }
            self.log(&line);
        }
    }

    /// A letter typed into a note or a chalk mark.
    fn typed(words: &mut String, key: Key, unicode: u32) {
        if key == Key::BACKSPACE {
            words.pop();
        } else if let Some(ch) = char::from_u32(unicode).filter(|c| !c.is_control()) {
            if words.chars().count() < dungeon_core::travel::NOTE_LENGTH {
                words.push(ch);
            }
        }
    }

    /// Keys while the map is open, or while words are being chalked.
    fn map_key(&mut self, key: Key, unicode: u32, echo: bool, shift: bool) {
        if let Some(mut words) = self.chalking.take() {
            match key {
                Key::ENTER | Key::KP_ENTER => {
                    self.messages.pop();
                    self.world.chalk_words(&words);
                    let px = self.player_pixel_center();
                    self.audio.play_at("chalk_mark", px, 0.0);
                    self.act(Action::Chalk);
                }
                Key::ESCAPE => {
                    self.messages.pop();
                    self.log("You put the chalk away.");
                }
                _ => {
                    Self::typed(&mut words, key, unicode);
                    self.chalking = Some(words);
                    self.show_chalking();
                }
            }
            return;
        }
        let Some(mut map) = self.map.clone() else {
            return;
        };
        let typing = map.bind().typing.clone();
        if let Some(mut words) = typing {
            match key {
                Key::ENTER | Key::KP_ENTER => {
                    let (x, y) = map.bind().cursor;
                    for e in self.world.write_note(x, y, &words) {
                        if let dungeon_core::Event::Message(text) = e {
                            self.log(&text);
                        }
                    }
                    map.bind_mut().typing = None;
                    let data = self.map_data();
                    map.bind_mut().show(data, false);
                }
                Key::ESCAPE => map.bind_mut().typing = None,
                _ => {
                    Self::typed(&mut words, key, unicode);
                    map.bind_mut().typing = Some(words);
                }
            }
            map.queue_redraw();
            return;
        }
        let far = if shift { 8 } else { 1 };
        let moved = match key {
            Key::KP_1 | Key::END => Some((-1, 1)),
            Key::KP_2 | Key::DOWN => Some((0, 1)),
            Key::KP_3 | Key::PAGEDOWN => Some((1, 1)),
            Key::KP_4 | Key::LEFT => Some((-1, 0)),
            Key::KP_6 | Key::RIGHT => Some((1, 0)),
            Key::KP_7 => Some((-1, -1)),
            Key::KP_8 | Key::UP => Some((0, -1)),
            Key::KP_9 | Key::PAGEUP => Some((1, -1)),
            _ => None,
        };
        if let Some((dx, dy)) = moved {
            map.bind_mut().nudge(dx * far, dy * far);
            self.map_cursor_moved();
            return;
        }
        if echo {
            return;
        }
        match key {
            Key::KP_ADD | Key::EQUAL | Key::PLUS => map.bind_mut().zoom(1),
            Key::KP_SUBTRACT | Key::MINUS => map.bind_mut().zoom(-1),
            Key::ENTER | Key::KP_ENTER => self.map_walk(),
            Key::N => {
                let (x, y) = map.bind().cursor;
                let pos = GridPos::new(self.world.player().pos.level, x, y);
                if self.world.is_remembered(pos) {
                    map.bind_mut().typing = Some(String::new());
                }
            }
            Key::DELETE => {
                let (x, y) = map.bind().cursor;
                for e in self.world.write_note(x, y, "") {
                    if let dungeon_core::Event::Message(text) = e {
                        self.log(&text);
                    }
                }
                let data = self.map_data();
                map.bind_mut().show(data, false);
            }
            Key::TAB => {
                map.bind_mut().next_mark();
                self.map_cursor_moved();
            }
            Key::HOME | Key::KP_5 => {
                let here = self.world.player().pos;
                map.bind_mut().go_to((here.x, here.y));
                self.map_cursor_moved();
            }
            Key::M | Key::ESCAPE => self.close_map(),
            _ => {}
        }
    }

    fn pointed_at(&self, mouse: Vector2) -> Option<GridPos> {
        let cell = (
            (mouse.x / TILE).floor() as i32,
            (mouse.y / TILE).floor() as i32,
        );
        let level = self.world.current_level();
        let pos = GridPos::new(self.world.player().pos.level, cell.0, cell.1);
        let creature = self
            .world
            .actor_at(pos)
            .is_some_and(|a| a != ActorId::PLAYER);
        level
            .cell(cell.0, cell.1)
            .filter(|c| {
                self.world.on_open_land(pos)
                    || self.world.whisperer_in_view() == Some(pos)
                    || !self.world.guide_waiting() && self.world.guide_position() == Some(pos)
                    || [
                        self.world.fighter_position(),
                        self.world.vergevil_position(),
                        self.world.lighter_position(),
                        self.world.chamberlain_position(),
                        self.world.odrun_position(),
                    ]
                    .contains(&Some(pos))
                        && self.world.is_visible(pos)
                    || self.world.radnar_at_alehouse() == Some(pos) && self.world.is_visible(pos)
                    || self.world.pavilion_guard_at(pos).is_some()
                        && self.world.is_visible(pos)
                        && !self.world.covered(pos)
                    // Concealed coffins and wall caches must not light up under the mouse.
                    || self.world.is_visible(pos)
                        && (crate::crypt::has_visible_contents(&self.world, c)
                            || creature
                            || self.world.walkers().iter().any(|w| w.pos == pos))
                    || self.villager_seen(pos).is_some()
                    || self.world.camp_caption(pos).is_some()
            })
            .map(|_| pos)
    }

    /// Whoever of the village is in plain sight on a tile.
    fn villager_seen(&self, pos: GridPos) -> Option<dungeon_core::village::Villager> {
        if !self.world.is_visible(pos) || self.world.covered(pos) {
            return None;
        }
        self.world.villagers().into_iter().find(|v| v.pos == pos)
    }

    fn hovered_pos(&self) -> Option<GridPos> {
        self.hover
            .map(|(x, y)| GridPos::new(self.world.player().pos.level, x, y))
    }

    /// Open gates can be bare ground, so they have no clickable entity.
    /// Read the mouth under the pointer or one in reach for keyboard play.
    pub(crate) fn burial_caption(&self) -> Option<String> {
        let here = self.world.player().pos;
        let mouse = (self.base().get_global_mouse_position() / TILE).floor();
        let pointed = GridPos::new(here.level, mouse.x as i32, mouse.y as i32);
        if self.world.at_camp() {
            let beside = Dir8::ALL.into_iter().map(|dir| {
                let (dx, dy) = dir.delta();
                here.offset(dx, dy)
            });
            return [pointed]
                .into_iter()
                .chain(beside)
                .find_map(|p| self.world.camp_caption(p));
        }
        if here.level != 0 {
            return None;
        }
        let near = Dir8::ALL.into_iter().map(|dir| {
            let (dx, dy) = dir.delta();
            here.offset(dx, dy)
        });
        [pointed, here].into_iter().chain(near).find_map(|p| {
            if self.world.current_level().tile(p.x, p.y)
                == dungeon_core::Tile::Mound(dungeon_core::tile::MOUND_ENTRANCE)
                && self.world.is_visible(p)
            {
                self.world.burial_label(p)
            } else {
                None
            }
        })
    }

    /// A meeting at arm's length also works for keyboard-only play.
    /// Looking at someone farther away requires a clear view of their cell.
    pub(crate) fn sister_portrait(&self) -> Option<&'static str> {
        let w = &self.world;
        let here = w.player().pos;
        let hover = self.hovered_pos();
        let talking = self.dealing() == Some(Trader::Patron);
        if !talking && self.any_panel_open() {
            return None;
        }
        if w.at_camp() {
            let buyer = |pos: GridPos| {
                w.camp_tile(pos) == Some('v')
                    && w.is_visible(pos)
                    && !w.covered(pos)
                    && w.current_level().cell(pos.x, pos.y).is_some_and(|cell| {
                        cell.structures.iter().any(|&id| {
                            let s = w.structure(id);
                            !s.gone && s.kind == StructureKind::CampFolk(Trader::Patron)
                        })
                    })
            };
            if talking
                || hover.is_some_and(buyer)
                || Dir8::ALL.into_iter().any(|dir| {
                    let (dx, dy) = dir.delta();
                    buyer(here.offset(dx, dy))
                })
            {
                return Some(if w.story().has("buyer_unveils") {
                    "portraits/ysveth"
                } else {
                    "portraits/ysveth_veiled"
                });
            }
            return None;
        }
        let depths = w.depths()?;
        let people = [
            (
                depths.wyrm.princess,
                if depths.wyrm.awake && depths.wyrm.chains_off {
                    "portraits/maelis"
                } else {
                    "portraits/maelis_sleeping"
                },
            ),
            (depths.end.sorceress, "portraits/ysveth"),
        ];
        people
            .into_iter()
            .filter_map(|(id, path)| {
                let actor = w.actor(id?);
                let pointed = Some(actor.pos) == hover;
                (actor.alive
                    && actor.pos.level == here.level
                    && (pointed || actor.pos.is_adjacent(here))
                    && w.is_visible(actor.pos))
                .then_some((pointed, path))
            })
            .max_by_key(|(pointed, _)| *pointed)
            .map(|(_, path)| path)
    }

    fn on_click(&mut self, button: MouseButton, point: Vector2) {
        // A click can arrive before the next hover update, particularly
        // while the camera is moving or a panel is closing.
        let local = self
            .base()
            .get_global_transform_with_canvas()
            .affine_inverse()
            * point;
        let tile = GridPos::new(
            self.world.player().pos.level,
            (local.x / TILE).floor() as i32,
            (local.y / TILE).floor() as i32,
        );
        if self.aim.is_some() {
            if button == MouseButton::LEFT {
                self.confirm_aim(tile);
            } else if button == MouseButton::RIGHT {
                self.aim = None;
            }
            return;
        }
        if std::mem::take(&mut self.choosing_dig) {
            if button == MouseButton::LEFT {
                self.act(Action::Dig(tile));
            }
            return;
        }
        if !self.any_panel_open()
            && crate::hud_ui::country_button_shown(self)
            && crate::hud_ui::COUNTRY_BUTTON.contains_point(point)
        {
            if button == MouseButton::LEFT {
                self.back_to_country();
            }
            return;
        }
        if let Some(n) = crate::hud_ui::move_at(self, point) {
            if button == MouseButton::LEFT {
                self.weapon_move(n);
            }
            return;
        }
        let dig = (button == MouseButton::RIGHT)
            .then(|| self.world.dig_label(tile))
            .flatten();
        if button == MouseButton::RIGHT {
            // The hand bar lies over the map.
            if let Some(n) = crate::hud_ui::hand_at(point).filter(|_| !self.inventory_visible()) {
                if let Some(item) = crate::hud_ui::in_hand(&self.world, n) {
                    self.item_menu(item, None, point);
                }
                return;
            }
        }
        // Water and the looter's own tile answer a right click though
        // nothing stands there to be pointed at.
        let bare = button == MouseButton::RIGHT
            && (tile == self.world.player().pos
                || dig.is_some()
                || !self.world.uses_at(tile).is_empty());
        let Some(pos) = self.pointed_at(local).or(bare.then_some(tile)) else {
            if button == MouseButton::LEFT {
                self.walk_by_click(tile);
            }
            return;
        };
        if button == MouseButton::LEFT {
            if self.world.whisperer_in_view() == Some(pos) && self.world.actor_at(pos).is_none() {
                self.talk_to_ghost();
                return;
            }
            if !self.world.guide_waiting() && self.world.guide_position() == Some(pos) {
                if self.world.at_camp() {
                    self.open_dialogue(
                        dungeon_core::dialogue::Topic::Advice(
                            dungeon_core::tutorial::Advice::Welcome,
                        ),
                        None,
                    );
                    return;
                }
                if let Some(topic) = self.world.latest_lesson() {
                    self.open_dialogue(topic, None);
                    return;
                }
            }
            if self.world.covered(pos) {
                if let Some(plot) = self.world.camp_plot(pos) {
                    self.log(&self.world.plot_name(plot));
                    let (x, y) = plot.outside();
                    self.act(Action::Travel(x, y - 1));
                }
                return;
            }
            // Talking comes before a strike. Explicit attacks remain on the menu.
            if let Some((target, Interaction::Talk)) = self.world.default_interaction(pos) {
                self.perform(target, Interaction::Talk);
                return;
            }
            // A click on a creature marks it and goes for it.
            let creature = self
                .world
                .actor_at(pos)
                .filter(|a| *a != ActorId::PLAYER && self.world.actor(*a).kind.stats().is_some());
            if let Some(creature) = creature {
                self.target = Some(creature);
                self.attack(self.plain_blow());
            } else if let Some((target, action)) = self.world.default_interaction(pos) {
                // A click on something open looks into it; a click on
                // the one already being looked into shuts it.
                let can_shut = self
                    .world
                    .interactions_at(pos)
                    .contains(&(target, Interaction::Close));
                let action =
                    if action == Interaction::Rummage && can_shut && self.looking_into(target) {
                        Interaction::Close
                    } else {
                        action
                    };
                self.perform(target, action);
            } else {
                self.walk_by_click(pos);
            }
        } else if button == MouseButton::RIGHT {
            let idle = self.world.interactions_at(pos).is_empty();
            if let Some(walker) = self.world.walkers().iter().find(|w| w.pos == pos && idle) {
                let line = self.world.walker_description(*walker);
                self.log(&line);
                return;
            }
            if let Some(mark) = self.world.wanderers_mark(pos).filter(|_| idle) {
                self.log(mark);
                return;
            }
            if let Some(v) = self.villager_seen(pos).filter(|_| idle) {
                self.log(&self.world.villager_description(v));
                return;
            }
            if self.world.covered(pos) {
                if let Some(plot) = self.world.camp_plot(pos) {
                    self.log(&self.world.plot_name(plot));
                }
                return;
            }
            self.tile_menu(pos, dig, point);
        }
    }

    /// A click on bare ground: a step if it is beside the looter, whatever
    /// else is about, and otherwise a walk there by the way they know.
    fn walk_by_click(&mut self, to: GridPos) {
        let here = self.world.player().pos;
        if to == here || !self.world.is_remembered(to) || !self.world.is_passable(to) {
            return;
        }
        let beside = Dir8::ALL
            .into_iter()
            .find(|d| here.offset(d.delta().0, d.delta().1) == to)
            .filter(|_| {
                self.world
                    .route_to(to.x, to.y)
                    .is_some_and(|r| r.len() == 1)
            });
        if let Some(dir) = beside {
            self.act(Action::Move(dir));
        } else {
            self.clicked = true;
            self.act(Action::Travel(to.x, to.y));
        }
    }

    /// The Use key: everything hands can be laid on from here. One
    /// choice is done at once; several are listed, to be picked by
    /// number.
    fn use_in_reach(&mut self) {
        let here = self.world.player().pos;
        let mut choices = Vec::new();
        let mut sides = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                for (target, action) in self.world.interactions_at(here.offset(dx, dy)) {
                    let hands_on = !matches!(
                        action,
                        Interaction::Examine | Interaction::Attack(_) | Interaction::Shove
                    );
                    // What is already being looked into needs no second look.
                    let shown = action == Interaction::Rummage
                        && (self.looking_into(target) || self.known_empty(target));
                    // One reach of water or one oak is as good as the next,
                    // and a night by the fire is the night under the roof
                    // beside it.
                    let again = choices.iter().any(|(t, a)| {
                        *a == action
                            && (action == Interaction::Outdoors(bushcraft::Work::Sleep)
                                || matches!(
                                    (target, t),
                                    (InteractionTarget::Ground(_), InteractionTarget::Ground(_))
                                ))
                    });
                    if hands_on
                        && !shown
                        && !again
                        && (action == Interaction::Talk
                            || matches!(
                                target,
                                InteractionTarget::Structure(_)
                                    | InteractionTarget::Trap(_)
                                    | InteractionTarget::Ground(_)
                            ))
                    {
                        choices.push((target, action));
                        sides.push(side_name(dx, dy));
                    }
                }
            }
        }
        // Somebody of the camp on their way past is no reason to ask.
        let passing = |(target, _): &(InteractionTarget, Interaction)| {
            matches!(target, InteractionTarget::Walker(p)
                if self.world.soul_at(*p).is_some_and(|s| s.does == Deed::Walk))
        };
        if !choices.iter().all(passing) {
            (choices, sides) = choices
                .into_iter()
                .zip(sides)
                .filter(|(choice, _)| !passing(choice))
                .unzip();
        }
        if choices.is_empty() {
            (choices, sides) = self.loose_beside();
        }
        match choices.len() {
            0 => {
                let tile = self.world.current_level().tile(here.x, here.y);
                if tile.level_change().is_some() || self.world.stair_beside().is_some() {
                    // Nothing else to use here but the stair itself.
                    self.act(Action::TakeStair);
                } else if let Some(bags) = self.world.bags_at_hand() {
                    self.act(bags);
                } else {
                    self.log("There is nothing in reach to use.");
                }
            }
            n if n > MOST_CHOICES => {
                // More than one list holds: ask which thing first.
                let mut groups: Vec<(Vec<(InteractionTarget, Interaction)>, &'static str)> =
                    Vec::new();
                for (choice, side) in choices.into_iter().zip(sides) {
                    match groups.iter_mut().find(|(g, _)| g[0].0 == choice.0) {
                        Some((group, _)) => group.push(choice),
                        None => groups.push((vec![choice], side)),
                    }
                }
                groups.truncate(MOST_CHOICES);
                let list: Vec<String> = groups
                    .iter()
                    .enumerate()
                    .map(|(n, (group, side))| {
                        format!("{}: the {}, {side}", n + 1, self.target_name(group[0].0))
                    })
                    .collect();
                self.log(&format!(
                    "There is a good deal in reach. Which? {}",
                    list.join("   ")
                ));
                self.choice_groups = groups;
            }
            _ => self.offer(choices, sides),
        }
    }

    /// What lies loose within a step, to be picked up.
    fn loose_beside(&self) -> (Vec<(InteractionTarget, Interaction)>, Vec<&'static str>) {
        let here = self.world.player().pos;
        let mut choices = Vec::new();
        let mut sides = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                let taken = self
                    .world
                    .interactions_at(here.offset(dx, dy))
                    .into_iter()
                    .find(|(target, action)| {
                        matches!(
                            (target, action),
                            (InteractionTarget::ItemsAt(_), Interaction::TakeAll)
                                | (InteractionTarget::Item(_), Interaction::Take)
                        )
                    });
                if let Some(found) = taken {
                    choices.push(found);
                    sides.push(side_name(dx, dy));
                }
            }
        }
        (choices, sides)
    }

    /// Whether the looter has looked into something and left nothing in it.
    fn known_empty(&self, target: InteractionTarget) -> bool {
        let InteractionTarget::Structure(s) = target else {
            return false;
        };
        self.world.structure(s).container.is_some_and(|c| {
            self.looked_into.contains(&c) && self.world.container(c).items().is_empty()
        })
    }

    /// Does the one thing offered, or lists what is offered to be
    /// picked by number.
    fn offer(
        &mut self,
        mut choices: Vec<(InteractionTarget, Interaction)>,
        sides: Vec<&'static str>,
    ) {
        if let [(target, action)] = choices[..] {
            // Nobody lifts the dead out of their grave, climbs a tree or goes
            // into deep water by a press of Use too many: that has to be
            // picked from the list.
            if !matches!(
                action,
                Interaction::GatherBones
                    | Interaction::Outdoors(bushcraft::Work::Climb | bushcraft::Work::Swim)
            ) {
                return self.perform(target, action);
            }
        }
        choices.truncate(MOST_CHOICES);
        let labels: Vec<String> = choices
            .iter()
            .map(|(t, a)| self.menu_label(*t, *a))
            .collect();
        // Two piles of rubble read alike: say which is which.
        let list: Vec<String> = labels
            .iter()
            .enumerate()
            .map(|(n, label)| {
                if labels.iter().filter(|l| *l == label).count() > 1 {
                    format!("{}: {label}, {}", n + 1, sides[n])
                } else {
                    format!("{}: {label}", n + 1)
                }
            })
            .collect();
        self.log(&format!("In reach: {}", list.join("   ")));
        self.choices = choices;
    }

    /// The plain name of a thing in the Use list.
    fn target_name(&self, target: InteractionTarget) -> &'static str {
        match target {
            InteractionTarget::Structure(s) => self.world.structure_name(s),
            InteractionTarget::Walker(p) if self.world.fighter_position() == Some(p) => {
                dungeon_core::text::text().term("fighter")
            }
            InteractionTarget::Walker(p) if self.world.vergevil_position() == Some(p) => {
                dungeon_core::text::text().term("lover")
            }
            InteractionTarget::Walker(p) if self.world.lighter_position() == Some(p) => {
                dungeon_core::text::text().term("hollow_boy")
            }
            InteractionTarget::Walker(p) if self.world.chamberlain_position() == Some(p) => {
                dungeon_core::text::text().term("chamberlain")
            }
            InteractionTarget::Walker(p) if self.world.odrun_position() == Some(p) => {
                dungeon_core::text::text().term("master")
            }
            InteractionTarget::Walker(p) if self.world.riders_in_camp().contains(&p) => {
                dungeon_core::ActorKind::KingsRider.name()
            }
            InteractionTarget::Walker(p) if self.world.radnar_at_alehouse() == Some(p) => {
                dungeon_core::text::text().term("guide")
            }
            InteractionTarget::Walker(p) => {
                if let Some(v) = self.world.villager_at(p) {
                    self.world.villager_name(v)
                } else if let Some(inside) = self.world.pavilion_guard_at(p) {
                    World::pavilion_guard_name(inside)
                } else if let Some(bg) = self.world.walker_at(p) {
                    bg.name()
                } else {
                    self.world.camp_hail_name(p).unwrap_or("burglar")
                }
            }
            InteractionTarget::Actor(a) => self.world.actor(a).kind.name(),
            InteractionTarget::Trap(t) => self.world.traps()[t as usize].kind.name(),
            InteractionTarget::Ground(at) => self.world.ground_name(at),
            _ => "thing",
        }
    }

    /// Whether the pack screen is open on what this structure holds.
    fn looking_into(&self, target: InteractionTarget) -> bool {
        let InteractionTarget::Structure(s) = target else {
            return false;
        };
        let held = self.world.structure(s).container;
        self.inventory_visible() && held.is_some() && self.open_storage.map(|(c, _)| c) == held
    }

    fn menu_label(&self, target: InteractionTarget, action: Interaction) -> String {
        if let Interaction::Outdoors(work) = action {
            let label = self.world.outdoor_label(target, work);
            let note = self.world.outdoor_note(target, work);
            return if note.is_empty() {
                label
            } else {
                format!("{label} ({})", note.trim_end_matches('.'))
            };
        }
        match target {
            InteractionTarget::Structure(_) if action == Interaction::SleepHome => action.label().into(),
            InteractionTarget::Structure(s) if action == Interaction::Force => format!(
                "Force {} (Might against Standard 10, {}%)",
                self.world.structure(s).kind.name(),
                self.world.force_chance()
            ),
            InteractionTarget::Structure(s) if matches!(action, Interaction::Work(_)) => {
                let Interaction::Work(job) = action else {
                    return String::new();
                };
                self.work_label(s, job)
            }
            InteractionTarget::Structure(s)
                if action == Interaction::Open
                    && self.world.structure(s).kind == StructureKind::Sarcophagus
                    && self.world.structure(s).state == OpenState::Closed =>
            {
                self.work_label(s, Job::PryLid)
            }
            InteractionTarget::Structure(s) if action == Interaction::Break => {
                let name = self.world.structure(s).kind.name();
                if self.world.can_break_open() {
                    format!(
                        "Break open the {name} (Might against Easy 8, {}%, 10 turns)",
                        self.world.break_chance()
                    )
                } else {
                    format!("Break open the {name} (needs an axe or something heavy in hand)")
                }
            }
            InteractionTarget::Structure(s)
                if action == Interaction::Open
                    && self.world.structure(s).kind == StructureKind::Coffin =>
            {
                let turns = if self
                    .world
                    .best_tool(dungeon_core::ItemKind::Crowbar)
                    .is_some()
                {
                    "10 turns with the crowbar"
                } else {
                    "20 turns without a crowbar"
                };
                format!("Pry the lid off the coffin ({turns}, 1 stamina)")
            }
            InteractionTarget::Structure(s) if action == Interaction::Unlock => {
                let name = self.world.structure(s).kind.name();
                if self.world.key_for(s).is_some() {
                    format!("Unlock the {name} with its key")
                } else if self
                    .world
                    .best_tool(dungeon_core::ItemKind::Lockpicks)
                    .is_none()
                {
                    format!("Pick the lock of the {name} (needs a set of picks)")
                } else {
                    format!(
                        "Pick the lock of the {name} (Crafting against Standard 10, {}%, 5 turns)",
                        self.world.pick_chance()
                    )
                }
            }
            InteractionTarget::Structure(s) if action == Interaction::Spike => {
                if self.world.structure(s).spiked {
                    "Knock the spike out from under the door".to_string()
                } else {
                    "Spike the door shut (1 spike)".to_string()
                }
            }
            InteractionTarget::Actor(_) if action == Interaction::SpeakName => {
                "Speak its true name (Lore against Standard 10; it may be tried again)".to_string()
            }
            InteractionTarget::Structure(_) if action == Interaction::ThrowGrapnel => {
                "Throw the grapnel up the shaft on your rope (Marksmanship against Standard, 2 turns, loud on a miss)".to_string()
            }
            InteractionTarget::Structure(_) if action == Interaction::FreeClimb => {
                "Climb the shaft bare-handed (Dodge against Hard, 2 stamina, 20 turns; a fall hurts)".to_string()
            }
            InteractionTarget::Actor(_) if action == Interaction::Parley => {
                "Speak with it about what you took (it waits to hear)".to_string()
            }
            InteractionTarget::Actor(_) if action == Interaction::Question => {
                "Ask what they saw while the thread held them".to_string()
            }
            InteractionTarget::Actor(_) if action == Interaction::TakeMask => {
                "Take the mask from its face (it will wake, and it will want it back)".to_string()
            }
            InteractionTarget::Structure(s) if action == Interaction::BurnMold => format!(
                "Burn the mold off the {} ({} turns; linen and parchment burn with it)",
                self.world.structure_name(s),
                dungeon_core::roster::BURN_MOLD_TURNS
            ),
            InteractionTarget::Structure(s)
                if action == Interaction::Rummage && self.world.structure(s).kind.is_openable() =>
            {
                format!("Look in the {}", self.world.structure(s).kind.name())
            }
            InteractionTarget::Structure(s) if action == Interaction::Smash => {
                format!("Smash the {} (loud)", self.world.structure(s).kind.name())
            }
            InteractionTarget::Structure(s) if action == Interaction::Lift => format!(
                "Lift the {} and carry it (needs a free hand)",
                self.world.structure(s).kind.name()
            ),
            InteractionTarget::Structure(_) if action == Interaction::Travel => {
                let trail = &dungeon_core::text::text().camp.trail;
                let label = if self.world.at_camp() {
                    &trail.outward
                } else {
                    &trail.homeward
                };
                label.replace("{duration}", &dungeon_core::road::duration(self.world.trail_ridden()))
            }
            InteractionTarget::Structure(s)
                if action == Interaction::Talk
                    && self.world.structure(s).kind
                        == dungeon_core::StructureKind::DeepSeal =>
            {
                "Speak to whoever is under the slab".into()
            }
            InteractionTarget::Actor(a)
                if action == Interaction::Talk
                    && self.world.actor(a).kind == ActorKind::LichDragon =>
            {
                "Answer the voice in the dark".into()
            }
            InteractionTarget::Actor(a)
                if action == Interaction::Talk
                    && self.world.actor(a).kind == ActorKind::Princess =>
            {
                format!("Talk to {}", dungeon_core::text::text().term("princess_short"))
            }
            InteractionTarget::Structure(s) if action == Interaction::Talk => {
                let at = self.world.structure(s).pos;
                if self.world.village_tile(at) == Some('=') {
                    return format!("Talk to {}", dungeon_core::Trader::Alewife.person().name);
                }
                match self.world.camp_tile(at) {
                    Some('=' | '!') => {
                        return format!("Talk to {}", dungeon_core::Trader::Keeper.person().name)
                    }
                    Some('?' | 'R') => {
                        return format!("Talk to {}", dungeon_core::Trader::Diggers.person().name)
                    }
                    Some('~') => return "Listen at the chalked table".into(),
                    Some('%') => return "Ask about work".into(),
                    _ => {}
                }
                match self.world.structure(s).kind {
                    StructureKind::CampFolk(trader) => {
                        format!("Talk to {}", trader.person().name)
                    }
                    kind => format!("Talk to {}", kind.name()),
                }
            }
            InteractionTarget::Structure(s) => {
                if action == Interaction::Rummage {
                    if let Some(command) = self.world.masonry_command(s) {
                        return command.into();
                    }
                }
                format!("{} the {}", action.label(), self.world.structure_name(s))
            }
            InteractionTarget::Item(i) => {
                format!("{} {}", action.label(), self.world.item(i).display_name())
            }
            InteractionTarget::Actor(a) => {
                let name = self.world.actor_name(a);
                match action {
                    Interaction::Attack(Blow::Move(m)) => format!(
                        "{}: {name} ({}% to hit, {}. {})",
                        m.name(),
                        self.world.attack_chance(a, Blow::Move(m)),
                        m.price(),
                        m.words().note.trim_end_matches('.')
                    ),
                    Interaction::Attack(blow) => format!(
                        "{} ({}%)",
                        match blow {
                            // Any aimed edge at a thrall goes for the thread.
                            Blow::Aimed(_)
                                if self.world.actor(a).kind == ActorKind::BloodBound
                                    && !self.world.actor(a).freed =>
                            {
                                format!("{}: {name} (an edge cuts the thread)", action.label())
                            }
                            Blow::Aimed(at) if self.world.known_weak_part(a) == Some(at) => {
                                format!("{}: {name}, weak there", action.label())
                            }
                            Blow::Aimed(_) => format!("{}: {name}", action.label()),
                            _ => format!("{} {name}", action.label()),
                        },
                        self.world.attack_chance(a, blow)
                    ),
                    _ => format!("{} {name}", action.label()),
                }
            }
            InteractionTarget::ItemsAt(_) | InteractionTarget::Ground(_) => {
                action.label().to_string()
            }
            InteractionTarget::Walker(_) => format!("{} {}",action.label(),self.target_name(target)),
            InteractionTarget::Trap(t) => {
                let name = self.world.traps()[t as usize].kind.name();
                if action == Interaction::Disarm {
                    format!(
                        "Disarm the {name} (Crafting, {}%, 10 turns; a bad slip sets it off)",
                        self.world.disarm_chance(t as usize)
                    )
                } else {
                    format!("{} the {name}", action.label())
                }
            }
        }
    }

    /// What a long job on a structure will ask, or how far along it is.
    fn work_label(&self, s: dungeon_core::StructureId, job: Job) -> String {
        let st = self.world.structure(s);
        let name = st.kind.name();
        if st.work_total > 0 {
            return format!(
                "{} the {name} (carry on: {} of {} turns done)",
                job.label(),
                st.work_done,
                st.work_total
            );
        }
        let spec = job.spec();
        format!(
            "{} the {name} ({} against {} {}, {}%, about {} turns)",
            job.label(),
            spec.skill.name(),
            spec.difficulty.name(),
            spec.difficulty.target(),
            self.world.task_chance(job),
            self.world.task_base_turns(job, s)
        )
    }

    fn perform(&mut self, target: InteractionTarget, action: Interaction) {
        if let (InteractionTarget::Structure(s), Interaction::SleepHome) = (target, action) {
            self.open_dialogue(dungeon_core::dialogue::Topic::Bedroll(s), None);
            return;
        }
        self.act(Action::Interact(target, action));
    }
}

/// One of the camp's people by the word the test scripts use.
fn qa_trader(who: &str) -> Option<Trader> {
    Some(match who {
        "diggers" => Trader::Diggers,
        "keeper" => Trader::Keeper,
        "smith" => Trader::Smith,
        "outfitter" => Trader::Outfitter,
        "fence" => Trader::Fence,
        "collector" => Trader::Collector,
        "goldsmith" => Trader::Goldsmith,
        "bonesetter" => Trader::Bonesetter,
        "hiring" => Trader::Hiring,
        "patron" => Trader::Patron,
        "witch" => Trader::Witch,
        "keepers" => Trader::Keepers,
        "farrier" => Trader::Farrier,
        "alewife" => Trader::Alewife,
        _ => return None,
    })
}

/// The figure with nothing in its hands: the painted ones have a sheet for
/// that, and one that is laid together never has anything.
pub(crate) fn bare(look: &str) -> String {
    if look.starts_with(figure::MADE) {
        look.to_string()
    } else {
        format!("{look}_bare")
    }
}

/// What the looter's figure is drawn from: the sheet of the body, dressed
/// (`figure.rs`), and those of what is held over it. In the old art the body
/// is the painted one of a background, and what is worn goes over it too.
pub(crate) fn dress(world: &World) -> (String, Vec<String>) {
    let look = figure::of_player(world);
    let made = look.starts_with(figure::MADE);
    use dungeon_core::{EquipSlot, ItemKind as K};
    let worn = |slot: EquipSlot| world.player().equipment[slot.index()].map(|i| (i, world.item(i)));
    let main = worn(EquipSlot::MainHand);
    let mut layers = Vec::new();
    // Two coats and five things for the head stand for all there are.
    let coats = [EquipSlot::Body, EquipSlot::Under];
    let coat = coats.into_iter().find_map(|slot| {
        worn(slot).and_then(|(_, it)| match it.kind {
            K::ChainmailCoat | K::MailHauberk | K::ScaleCoat | K::Breastplate | K::Cuirass => {
                Some("armour_mail")
            }
            K::LeatherCoat | K::StuddedCoat | K::HideVest | K::PaddedJack => Some("armour_leather"),
            _ => None,
        })
    });
    layers.extend(coat.filter(|_| !made).map(str::to_string));
    if let Some((_, it)) = worn(EquipSlot::Head).filter(|_| !made) {
        match it.kind {
            K::ChainmailCoif
            | K::Skullcap
            | K::NasalHelm
            | K::HornedHelm
            | K::CrestedHelm
            | K::GreatHelm => layers.push("helm_coif".to_string()),
            K::LampbearersHelm => layers.push("helm_lamp".to_string()),
            K::MournersHood | K::WoolHood | K::WolfHood => layers.push("helm_hood".to_string()),
            K::CrownOfTheLowDoor => layers.push("helm_crown".to_string()),
            K::LeatherCap | K::FeltHat => layers.push("helm_cap".to_string()),
            _ => {}
        }
    }
    let off = worn(EquipSlot::OffHand).filter(|(id, _)| Some(*id) != main.map(|m| m.0));
    if let Some((_, it)) = off {
        match it.kind {
            K::Shield => layers.push("off_shield".to_string()),
            K::Torch if it.lit => layers.push("off_torch".to_string()),
            K::OilLamp | K::GraveLamp => {
                if let Some(lamp) = held_sheet(it.kind, it.lit) {
                    layers.push(format!("off_{lamp}"));
                }
            }
            _ => {}
        }
    }
    let held = main.and_then(|(_, it)| held_sheet(it.kind, it.lit));
    let caster = matches!(
        world.background(),
        Some(Background::Mage | Background::Sorcerer)
    );
    if caster && main.is_none() {
        // The painted figure has the flame in hand already.
        if made {
            layers.push("held_flame".to_string());
        }
        return (look, layers);
    }
    if let Some(held) = held {
        layers.push(format!("held_{held}"));
    }
    (bare(&look), layers)
}

/// A log line as a looter in dread reads it back: `age` lines older than
/// the newest.
fn unsettled(line: &str, fear: dungeon_core::dread::Fear, age: usize) -> String {
    use dungeon_core::dread::Fear;
    match fear {
        _ if age == 0 => line.to_string(),
        Fear::Steady => line.to_string(),
        Fear::Shaken => format!("[shake rate=4.0 level=3]{line}[/shake]"),
        Fear::Haunted if age < 3 => format!("[shake rate=7.0 level=6]{line}[/shake]"),
        Fear::Haunted => {
            format!("[shake rate=9.0 level=9][color=#9a8c8c]{line}[/color][/shake]")
        }
    }
}

impl Game {
    /// A test hook has moved the looter: what was said goes to the log,
    /// and the camera follows.
    fn qa_moved(&mut self, events: Vec<Event>) {
        for event in events {
            if let Event::Message(text) = event {
                self.log(&text);
            }
        }
        self.clear_the_ground();
        let target = self.player_pixel_center();
        if let Some(camera) = &mut self.camera {
            camera.set_position(target);
            camera.reset_smoothing();
        }
    }

    /// Whether this game is the main scene of a run that asked for a
    /// scripted scenario: then it hands over to `res://tests/smoke.tscn`.
    fn hands_over_to_the_runner(&mut self) -> bool {
        let scripted = godot::classes::Os::singleton()
            .get_cmdline_user_args()
            .as_slice()
            .iter()
            .any(|a| a.to_string().starts_with("--scenario="));
        if !scripted || !self.base().is_inside_tree() {
            return false;
        }
        let mut tree = self.base().get_tree();
        let main = tree
            .get_current_scene()
            .is_some_and(|scene| scene.instance_id() == self.base().instance_id());
        if !main {
            return false;
        }
        tree.call_deferred(
            "change_scene_to_file",
            &["res://tests/smoke.tscn".to_variant()],
        );
        true
    }
}

pub(crate) fn held_sheet(kind: dungeon_core::ItemKind, lit: bool) -> Option<&'static str> {
    use dungeon_core::ItemKind as K;
    Some(match kind {
        K::Sword => "sword",
        K::DungeonBlade => "blade",
        K::HungryBlade => "hungry",
        K::SpeakingBlade => "speaking",
        K::TwoHandedSword | K::GreatSword => "greatsword",
        K::Dagger | K::Knife => "dagger",
        K::Spear | K::OldStandfast => "spear",
        K::ProbingPole => "pole",
        K::Axe | K::Handaxe => "axe",
        K::TwoHandedAxe => "greataxe",
        K::Mace => "mace",
        K::TwoHandedMace => "maul",
        K::Pickaxe => "pick",
        K::Shovel => "shovel",
        K::Crowbar => "crowbar",
        K::Bow => "bow",
        K::HornBow => "hornbow",
        K::LongBow => "longbow",
        K::HandCrossbow => "handbow",
        K::Crossbow => "crossbow",
        K::HeavyCrossbow => "heavybow",
        K::Sling => "sling",
        K::ShortSword => "shortsword",
        K::LongSword => "longsword",
        K::Falchion => "falchion",
        K::Estoc => "estoc",
        K::Pike => "pike",
        K::Halberd => "halberd",
        K::Javelin => "javelin",
        K::WarHammer => "warhammer",
        K::Flail => "flail",
        K::Quarterstaff => "staff",
        K::Torch if lit => "torch",
        K::OilLamp | K::GraveLamp if lit => "lamp",
        K::OilLamp | K::GraveLamp => "lamp_unlit",
        _ => return None,
    })
}
