//! The original GameMaker sprites, exported as horizontal strips into
//! `godot/art` (one frame after another, left to right).
//!
//! Every draw function returns whether it drew something. When a sprite is
//! missing, or a thing has no art yet, the caller falls back to the simple
//! shapes in `paint`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use dungeon_core::below::Dweller;
use dungeon_core::bushcraft::Raised;
use dungeon_core::clothes::Dye;
use dungeon_core::gate::Fallen;
use dungeon_core::jobs::Sought;
use dungeon_core::look::Look;
use dungeon_core::spots::Spot;
use dungeon_core::wildlife::Carcass;
use dungeon_core::{
    vergevil::Bed, Dressing, Item, ItemKind, OpenState, Prop, Scenery, Structure, StructureKind,
    Tile, Trader, Trap, TrapKind,
};
use godot::classes::{AtlasTexture, CanvasItem, ResourceLoader, Texture2D};
use godot::prelude::*;

use crate::crypt::Style;
use crate::figure::{Sheet, MADE};
use crate::flora::{worn_look, worn_square, Worn};
use crate::paint::TILE;
use crate::wardrobe::{cloth, liquid, recoloured, LIQUID, WOOL};

/// File stem and width of one frame in pixels.
const SPRITES: &[(&str, f32)] = &[
    ("spr_grass_new", 64.0),
    ("spr_wall_tileset", 32.0),
    ("spr_barrows_tileset_2", 64.0),
    ("spr_chest", 32.0),
    ("spr_door", 32.0),
    ("spr_sarcophagus", 32.0),
    ("spr_statue", 32.0),
    ("spr_i_sword", 32.0),
    ("spr_i_torch", 32.0),
    ("spr_i_arm_chainmail_2", 32.0),
    ("spr_i_bag", 32.0),
    ("spr_i_sword_inv", 32.0),
    ("spr_i_arm_chainmail_inv", 32.0),
    ("spr_i_torch_inv", 16.0),
    ("spr_pc_sorcer_a", 32.0),
    ("spr_pc_sorcer_d", 32.0),
    ("UI_slots", 32.0),
    ("UI_cont_slots", 32.0),
];

/// How many tiles across the Wyrm is drawn, an odd number. It stands on
/// one, as everything does.
pub const WYRM_TILES: i32 = 3;
/// How far down a figure its hips are.
const HIPS: f32 = 40. / 64.;

/// Only the standing figure and its clothes stop at the saddle. The
/// bottom of a shield, bow or lantern can hang well below the belt.
fn seated_height(layer: &str) -> f32 {
    if layer.starts_with("held_") || layer.starts_with("off_") {
        1.
    } else {
        HIPS
    }
}

/// The frames of a creature strip, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Idle = 0,
    Shift = 1,
    Strike = 2,
    Fallen = 3,
}

#[derive(Default)]
pub struct Art {
    sprites: HashMap<&'static str, (Gd<Texture2D>, f32)>,
    /// The generated set in the subfolders of `godot/art`, by path under
    /// it, loaded the first time each is wanted. `None` is "looked, and
    /// there is no such file".
    sheets: RefCell<HashMap<String, Option<Gd<Texture2D>>>>,
    /// The sheets that figures are laid together from, and the figures
    /// (`figure.rs`).
    pub(crate) parts: RefCell<HashMap<String, Sheet>>,
    pub(crate) figures: RefCell<HashMap<String, Sheet>>,
}

/// The file name the art set uses for a thing: its name with spaces and
/// dashes turned into underscores, and apostrophes left out.
/// The file an item's picture is in: by its kind, or by the stone for a
/// gem someone has named.
fn item_slug(item: &Item) -> String {
    match (item.kind, item.gem) {
        (ItemKind::Gem, Some(gem)) if item.identified => slug(gem.name()),
        (ItemKind::WoodenMug, _) if item.fuel == 0 => "empty_mug".into(),
        (ItemKind::Caltrops, _) if item.is_scattered() => "caltrops_scattered".into(),
        (ItemKind::WatchCandle, _) if item.lit => "watch_candle_lit".into(),
        (kind @ (ItemKind::OilLamp | ItemKind::GraveLamp), _) if !item.lit => {
            format!("{}_unlit", slug(kind.name()))
        }
        (ItemKind::PotionFlask, _) if item.fuel != 0 => match item.contents() {
            None => "potion_flask_empty".into(),
            Some(c) if c.draughts < 3 => format!("potion_flask_{}", c.draughts),
            Some(_) => "potion_flask".into(),
        },
        (kind, _) => slug(kind.name()),
    }
}

/// The column of a kind of item in the `ui/kit` sheet, which holds the
/// compact drawings the pack uses.
pub fn kit_frame(kind: ItemKind) -> Option<u32> {
    use ItemKind::*;
    Some(match kind {
        Dagger => 0,
        Sword => 1,
        Knife => 2,
        Torch => 3,
        Bag => 4,
        Rations => 5,
        LinenTunic => 6,
        ChainmailCoat => 7,
        LeatherCoat => 8,
        LeatherCap => 9,
        Bandage => 10,
        Waterskin => 11,
        HealingDraught => 12,
        Sandals => 13,
        Axe => 14,
        TwoHandedAxe => 15,
        Pickaxe => 16,
        Shovel => 17,
        ShortSword => 18,
        LongSword => 19,
        TwoHandedSword => 20,
        GreatSword => 21,
        Falchion => 22,
        Estoc => 23,
        DungeonBlade => 24,
        HungryBlade => 25,
        SpeakingBlade => 26,
        Spear => 27,
        OldStandfast => 28,
        Javelin => 29,
        Pike => 30,
        Halberd => 31,
        ProbingPole => 32,
        Quarterstaff => 33,
        Crowbar => 34,
        Bow => 35,
        LongBow => 36,
        HornBow => 37,
        Sling => 38,
        Mace => 39,
        TwoHandedMace => 40,
        WarHammer => 41,
        Handaxe => 42,
        Flail => 43,
        _ => return None,
    })
}

/// The file with the pack picture of a kind of item, under `godot/art`.
/// Those in the `ui/kit` sheet are drawn from there instead.
pub fn pack_picture(kind: ItemKind) -> String {
    format!("items/{}_inv", slug(kind.name()))
}

/// The name the player sprites of a background are filed under.
pub fn background_slug(background: dungeon_core::Background) -> String {
    slug(&background.name().to_lowercase())
}

/// Striking off the irons after the doom clock runs out leaves her asleep.
pub(crate) fn princess_look(wyrm: &dungeon_core::wyrm::WyrmState) -> &'static str {
    if !wyrm.chains_off {
        "princess"
    } else if wyrm.awake {
        "princess_free"
    } else {
        "princess_sleeping"
    }
}

fn slug(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '\'')
        .map(|c| if c == ' ' || c == '-' { '_' } else { c })
        .collect()
}

/// Broken flags only join the fragments on their four actual edges.
pub(crate) fn old_road_frame(world: &dungeon_core::World, p: dungeon_core::GridPos) -> u32 {
    let mut mask = 0;
    for (i, d) in dungeon_core::Dir8::ALL[..4].iter().enumerate() {
        let (x, y) = d.delta();
        if world.on_old_road(p.offset(x, y)) {
            mask |= 1 << i;
        }
    }
    mask + 16 * (p.x * 17 + p.y * 11 + p.x * p.y).rem_euclid(3) as u32
}

/// The rows of `surface/ground.png` that are more than something growing.
const BOG: i32 = 6;
// Dry ground too, though they lie on the sheet below the wet.
const PLOUGH: i32 = 9;
const ROCK: i32 = 10;

/// The kind of ground on a surface tile, where it is more than the moor.
fn ground_kind(level: &dungeon_core::Level, x: i32, y: i32) -> Option<i32> {
    let cover = |tile: Tile| match tile.cover()? {
        dungeon_core::Cover::Plough => Some(PLOUGH),
        cover => Some(cover as i32),
    };
    // What grows on that many sides of a tile.
    let round = |sides: usize| {
        let all: Vec<i32> = dungeon_core::Dir8::ALL[..4]
            .iter()
            .filter_map(|d| cover(level.tile(x + d.delta().0, y + d.delta().1)))
            .collect();
        let often = |k: &&i32| all.iter().filter(|o| o == k).count() >= sides;
        all.iter().find(often).copied()
    };
    match level.tile(x, y) {
        Tile::Bog { .. } => Some(BOG),
        Tile::Water { deep } => Some(BOG + 1 + i32::from(deep)),
        Tile::Boards { water } => Some(BOG + i32::from(water)),
        Tile::Crag { .. } => Some(ROCK),
        // A tree stands in what grows on both sides of it.
        Tile::Tree { .. } => round(2),
        // One bare tile in the middle of it would be a hole and no clearing.
        tile @ Tile::Grass { .. } => cover(tile).or_else(|| round(4)),
        _ => None,
    }
}

/// The first row of `surface/ground_corners.png` that belongs to the old road.
pub(crate) const ROAD_CORNERS: i32 = (PLOUGH + 1) * 4;

/// Where the ground on two sides of a tile that meet spills over into the
/// corner between them, the lowest first: the row of
/// `surface/ground_corners.png` for each.
pub(crate) fn ground_corners(level: &dungeon_core::Level, x: i32, y: i32) -> Vec<i32> {
    // Of two kinds of ground one gives way, or both would take a bite out
    // of the other all along a slanting edge.
    let rank = |k: Option<i32>| match k {
        None => 0,
        Some(PLOUGH) => 1,
        Some(k) => k + 2,
    };
    // The old road, which lies over all of them: its own corners where it
    // goes on all round, and those of the tiles beside it.
    let road = level.tile(x, y) == Tile::Path;
    let own = ground_kind(level, x, y);
    let gives_way = matches!(
        level.tile(x, y),
        Tile::Grass { .. } | Tile::Tree { .. } | Tile::Bog { .. } | Tile::Water { .. }
    );
    if !gives_way && !road {
        return Vec::new();
    }
    let sides = &dungeon_core::Dir8::ALL[..4];
    let mut found = Vec::new();
    let mut paved = Vec::new();
    for corner in 0..4 {
        let (a, b) = (sides[corner].delta(), sides[(corner + 1) % 4].delta());
        let round = [a, b, (a.0 + b.0, a.1 + b.1)];
        if round.map(|(dx, dy)| level.tile(x + dx, y + dy)) == [Tile::Path; 3] {
            paved.push(ROAD_CORNERS + corner as i32 + if road { 0 } else { 4 });
        }
        if road {
            continue;
        }
        let round = round.map(|(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            level
                .in_bounds(x, y)
                .then(|| ground_kind(level, x, y))
                .flatten()
        });
        let Some(k) = round.iter().copied().min_by_key(|k| rank(*k)).flatten() else {
            continue;
        };
        // Water is water, however deep, and marsh wherever it is wet.
        let whole = match k {
            BOG..PLOUGH => round
                .iter()
                .all(|o| o.is_some_and(|o| (k..PLOUGH).contains(&o))),
            _ => round.iter().all(|o| *o == Some(k)),
        };
        if whole && k != ROCK && rank(Some(k)) > rank(own) {
            found.push((k, corner as i32));
        }
    }
    found.sort_by_key(|(k, _)| rank(Some(*k)));
    found
        .into_iter()
        .map(|(k, corner)| k * 4 + corner)
        .chain(paved)
        .collect()
}

/// The kinds of ground lying on a surface tile, the lowest first: the row
/// of each in `surface/ground.png`, and on which sides it goes on.
pub(crate) fn ground_layers(level: &dungeon_core::Level, x: i32, y: i32) -> Vec<(i32, i32)> {
    let sides = |x: i32, y: i32| {
        dungeon_core::Dir8::ALL[..4].iter().map(move |d| {
            let (dx, dy) = d.delta();
            (x + dx, y + dy)
        })
    };
    let kind = |x: i32, y: i32| ground_kind(level, x, y);
    let watery = |k: i32| (BOG..PLOUGH).contains(&k);
    // What a causeway was carried over shows at its sides.
    let under = |x: i32, y: i32| {
        if level.tile(x, y) != Tile::Path {
            return None;
        }
        let wet: Vec<i32> = sides(x, y)
            .filter_map(|(a, b)| kind(a, b).filter(|&k| watery(k)))
            .collect();
        let most = wet.iter().copied().max()?;
        (wet.len() > 1).then_some(most.min(BOG + 1))
    };
    let around: Vec<Option<i32>> = sides(x, y)
        .map(|(a, b)| {
            // The moor goes on past the edge of the field.
            if level.in_bounds(a, b) {
                kind(a, b).or_else(|| under(a, b))
            } else {
                kind(x, y)
            }
        })
        .collect();
    let mask = |same: &dyn Fn(i32) -> bool| {
        around
            .iter()
            .enumerate()
            .filter(|(_, k)| k.is_some_and(same))
            .fold(0, |m, (i, _)| m | 1 << i)
    };
    let wet = watery;
    match kind(x, y) {
        Some(k) if !wet(k) => vec![(k, mask(&|o| o == k))],
        Some(BOG) => vec![(BOG, mask(&wet))],
        Some(k) => {
            let mut layers = Vec::new();
            if around.contains(&Some(BOG)) {
                layers.push((BOG, mask(&wet)));
            }
            layers.push((BOG + 1, mask(&|o| wet(o) && o > BOG)));
            if k == BOG + 2 {
                layers.push((k, mask(&|o| o == k)));
            }
            layers
        }
        None => under(x, y).map(|k| (k, 15)).into_iter().collect(),
    }
}

/// A frame of `surface/growth.png`. It stands on the middle tile of its
/// foot, and reaches a tile to each side and two up.
const GROWTH: Vector2 = Vector2::new(64., 72.);

/// Which frame of the sheet a tree or a crag is.
pub(crate) fn growth_frame(tile: Tile) -> Option<Rect2> {
    let n = match tile {
        Tile::Tree { variant } => variant,
        Tile::Crag { variant } => 8 * dungeon_core::Growth::ALL.len() as u8 + variant % 8,
        _ => return None,
    };
    let at = Vector2::new((n % 8) as f32, (n / 8) as f32);
    Some(Rect2::new(at * GROWTH, GROWTH))
}

/// A frame of `surface/crag.png`: the top of the rock most of a tile up,
/// and under it the face, where it falls away to the south.
const CRAG: Vector2 = Vector2::new(TILE, 56.);

/// How far up one storey of rock stands on the one below it, in pixels.
const STOREY: f32 = 20.;

/// How many storeys the rock on a tile has, of three: the further from its
/// edge the more, along a line that wanders. The third is where snow lies.
pub(crate) fn storeys(level: &dungeon_core::Level, x: i32, y: i32) -> i32 {
    /// Nothing is higher this far in than any nearer the edge.
    const FAR: i32 = 9;
    let rock = |x, y| !level.in_bounds(x, y) || matches!(level.tile(x, y), Tile::Crag { .. });
    if !rock(x, y) {
        return 0;
    }
    let ring = |d: i32| {
        (-d..=d).all(|k| rock(x + k, y - d) && rock(x + k, y + d))
            && (1 - d..d).all(|k| rock(x - d, y + k) && rock(x + d, y + k))
    };
    let inside = (1..FAR).find(|d| !ring(*d)).unwrap_or(FAR) as f32;
    let (u, v) = (x as f32, y as f32);
    let sway = (u * 0.55 + (v * 0.4).sin() * 1.5).sin() + (v * 0.6 + u * 0.2).sin();
    1 + i32::from(inside >= 3. + sway * 0.5) + i32::from(inside >= 6.5 + sway * 0.7)
}

/// Which frame of its sheet a storey of rock is on a tile, by the sides it
/// goes on to.
fn crag_frame(high: &[i32; 5], storey: i32, pos: Vector2i) -> Rect2 {
    let mask = high[1..]
        .iter()
        .enumerate()
        .filter(|(_, h)| **h >= storey)
        .fold(0, |m, (i, _)| m | 1 << i);
    let look = pos.x.rem_euclid(4) + 4 * pos.y.rem_euclid(4) + 16 * (storey - 1);
    Rect2::new(Vector2::new(look as f32, mask as f32) * CRAG, CRAG)
}

/// What has taken root on a ledge out of reach, now and then.
fn on_a_ledge(high: &[i32; 5], x: i32, y: i32) -> Option<Tile> {
    let flat = high.iter().all(|h| *h == high[0]) && high[0] < 3;
    let roll = (x.wrapping_mul(7349) ^ y.wrapping_mul(9151)).rem_euclid(977) as u32;
    let kind = match roll % 61 {
        0 | 1 => dungeon_core::Growth::Young,
        2 => dungeon_core::Growth::Boulder,
        3 => dungeon_core::Growth::Dead,
        4 | 5 => dungeon_core::Growth::Thorn,
        6 => dungeon_core::Growth::Pine,
        _ => return None,
    };
    flat.then(|| kind.tile(roll / 61))
}

/// Where the frame of what stands on a tile begins, in pixels.
pub(crate) fn growth_corner(pos: Vector2i) -> Vector2 {
    pos.to_vector2() * TILE + Vector2::new((TILE - GROWTH.x) / 2., TILE - GROWTH.y)
}

/// Where a layer of a tile lies on the ground sheet, in tiles.
pub(crate) fn ground_source((row, mask): (i32, i32), x: i32, y: i32) -> (i32, i32) {
    (
        mask % 4 * 4 + x.rem_euclid(4),
        row * 16 + mask / 4 * 4 + y.rem_euclid(4),
    )
}

/// The outer few tiles of the painting are the shadow beyond the bank.
/// Both the map and the field sample the same rectangle, before the mounds.
pub(crate) fn crown_area(world: &dungeon_core::World) -> Option<Rect2i> {
    let (center, radius) = world.crown()?;
    let r = (radius as f32 / 0.93).round() as i32;
    Some(Rect2i::new(
        Vector2i::new(center.x - r, center.y - r),
        Vector2i::splat(2 * r + 1),
    ))
}

/// Slice each hill in world coordinates, even where it crosses a chunk.
pub(crate) struct Barrow {
    pub(crate) rect: Rect2i,
    mouth: Vector2i,
    style: Style,
}

impl Barrow {
    /// Use the same half of the sheet and the same light on the travel map.
    pub(crate) fn painting(&self, art: &Art) -> Option<(Gd<Texture2D>, Rect2, Color)> {
        let texture = art.sheet(self.style.hill())?;
        let size = texture.get_size() * Vector2::new(0.5, 1.);
        let variant = Art::look_at(self.mouth.to_vector2() * TILE, 2);
        let source = Rect2::new(Vector2::new(size.x * variant as f32, 0.), size);
        let tint = match (self.mouth.x * 7 + self.mouth.y) % 3 {
            0 => Color::from_rgb(0.82, 0.94, 0.98),
            1 => Color::from_rgb(1., 0.91, 0.83),
            _ => Color::WHITE,
        };
        Some((texture, source, tint))
    }

    pub fn in_chunk(world: &dungeon_core::World, chunk: Rect2i) -> Vec<Self> {
        world
            .mounds()
            .iter()
            .enumerate()
            .filter_map(|(i, &(pos, _))| {
                let mouth = Vector2i::new(pos.x, pos.y);
                let (left, top, w, h) = world.mound_info(i).map(|m| m.rect).unwrap_or_else(|| {
                    // The small practice field predates the field profiles.
                    let map = &world.levels[0];
                    let hill = |x, y| matches!(map.tile(x, y), Tile::Mound(_));
                    let (mut l, mut r, mut t) = (pos.x, pos.x, pos.y);
                    while hill(l - 1, pos.y) {
                        l -= 1;
                    }
                    while hill(r + 1, pos.y) {
                        r += 1;
                    }
                    while hill(pos.x, t - 1) {
                        t -= 1;
                    }
                    (l, t, r - l + 1, pos.y - t + 1)
                });
                let rect = Rect2i::new(Vector2i::new(left, top), Vector2i::new(w, h));
                if !rect.grow(2).intersects(chunk) {
                    return None;
                }
                let style = world.mound_info(i).map_or(
                    match w {
                        ..=7 => Style::Cairn,
                        8..=13 => Style::Barrow,
                        _ => Style::Great,
                    },
                    Style::from_mound,
                );
                Some(Self { rect, mouth, style })
            })
            .collect()
    }
}

/// The strip of a wild animal: standing twice, at a run, dead, feeding.
/// A frame of `surface/spots.png`.
pub(crate) const SPOT: Vector2 = Vector2::new(64., 96.);

fn carcass_sheet(what: Carcass) -> &'static str {
    match what {
        Carcass::Stag => "creatures/deer",
        Carcass::Hind => "creatures/deer_hind",
        Carcass::Rabbit => "creatures/rabbit",
        Carcass::Fox => "creatures/fox",
        Carcass::Boar => "creatures/boar",
        Carcass::Wolf => "creatures/wolf",
        Carcass::Bear => "creatures/bear",
        Carcass::Elk => "creatures/elk",
        Carcass::Grouse => "creatures/grouse",
        Carcass::Duck => "creatures/duck",
        Carcass::Sheep => "creatures/sheep",
    }
}

fn fallen_sheet(who: Fallen) -> &'static str {
    match who {
        Fallen::Rider => "structures/dead_rider",
        Fallen::Sergeant => "structures/dead_sergeant",
    }
}

/// Whoever a job of the village leads to.
fn sought_sheet(who: Sought) -> &'static str {
    match who {
        Sought::Digger => "structures/sought_digger",
        Sought::Carrier => "structures/sought_carrier",
        Sought::Hallam => "structures/sought_hallam",
        Sought::Boy => "structures/sought_boy",
        Sought::DeadBoy => "structures/sought_dead_boy",
    }
}

fn dweller_sheet(who: Dweller) -> &'static str {
    match who {
        Dweller::Elder => "creatures/hollow_elder",
        Dweller::Lighter => "creatures/hollow_boy",
        Dweller::Child => "creatures/hollow_child",
        Dweller::King => "creatures/ghoul_king",
        Dweller::Courtier => "creatures/ghoul_guest",
        Dweller::Pallet => "structures/pallet",
        Dweller::Lamp => "structures/kept_lamp",
        Dweller::Table => "structures/hollow_table",
        Dweller::Board => "structures/king_table",
        Dweller::Skulls => "structures/three_skulls",
    }
}

/// Whether the options ask for the art as it was before the new figures.
/// One switch for every `Art` there is; each looks when it draws.
static OLD_ART: AtomicBool = AtomicBool::new(false);

pub(crate) fn old_art() -> bool {
    OLD_ART.load(Ordering::Relaxed)
}

/// True if that changed anything.
pub(crate) fn set_old_art(old: bool) -> bool {
    OLD_ART.swap(old, Ordering::Relaxed) != old
}

/// Where the picture of this name is, for text that shows it by its path.
pub(crate) fn res_path(name: &str) -> String {
    let new = format!("res://art/heroic/{name}.png");
    if !old_art() && ResourceLoader::singleton().exists(&new) {
        return new;
    }
    format!("res://art/{name}.png")
}

impl Art {
    /// Turf is continuous across the field. The entrance never stretches
    /// with the mound, so the open passage is exactly one tile wide.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn field_tile(
        &self,
        c: &mut Gd<CanvasItem>,
        hills: &[Barrow],
        world: &dungeon_core::World,
        pos: Vector2i,
        tile: Tile,
        mouth: Option<u32>,
        level: usize,
    ) -> bool {
        let Some(moor) = self.sheet("surface/moor") else {
            return false;
        };
        let at = pos.to_vector2() * TILE;
        let dest = Self::cell_rect(at);
        let source = Vector2::new(
            at.x % moor.get_width() as f32,
            at.y % moor.get_height() as f32,
        );
        c.draw_texture_rect_region(&moor, dest, Self::cell_rect(source));
        if let Some(area) = crown_area(world).filter(|area| level == 0 && area.contains_point(pos))
        {
            if let Some(bank) = self.sheet("surface/crown") {
                let step = bank.get_size() / area.size.to_vector2();
                let corner = (pos - area.position).to_vector2() * step;
                c.draw_texture_rect_region(&bank, dest, Rect2::new(corner, step));
            }
        }
        if let Some(ground) = self.sheet("surface/ground") {
            for layer in ground_layers(&world.levels[level], pos.x, pos.y) {
                let (u, v) = ground_source(layer, pos.x, pos.y);
                let source = Vector2::new(u as f32, v as f32) * TILE;
                c.draw_texture_rect_region(&ground, dest, Self::cell_rect(source));
            }
        } else if matches!(
            tile,
            Tile::Bog { .. } | Tile::Water { .. } | Tile::Boards { .. }
        ) {
            return false;
        }
        if tile == Tile::Path {
            let p = dungeon_core::GridPos::new(level, pos.x, pos.y);
            return self.blit_sheet(c, "surface/old_road", old_road_frame(world, p), at, false);
        }
        for hill in hills {
            let delta = pos - hill.mouth;
            if matches!(tile, Tile::Mound(_)) && hill.rect.contains_point(pos) {
                let Some((texture, source, tint)) = hill.painting(self) else {
                    return false;
                };
                let step = source.size / hill.rect.size.to_vector2();
                let corner = (pos - hill.rect.position).to_vector2() * step + source.position;
                c.draw_texture_rect_region_ex(&texture, dest, Rect2::new(corner, step))
                    .modulate(tint)
                    .done();
                if delta.x.abs() <= 2
                    && (-2..=0).contains(&delta.y)
                    && !crate::crypt::gate(self, c, hill.style, delta, at)
                    && delta.x.abs() <= 1
                    && delta.y >= -1
                {
                    let Some(gate) = self.sheet("surface/portal") else {
                        return false;
                    };
                    let src = (delta + Vector2i::ONE).to_vector2() * TILE;
                    c.draw_texture_rect_region(&gate, dest, Self::cell_rect(src));
                }
                return mouth.is_none_or(|frame| {
                    self.blit_sheet(c, "surface/thresholds", frame, at, false)
                });
            }
            if matches!(tile, Tile::Grass { .. })
                && delta.x.abs() <= 1
                && (1..=2).contains(&delta.y)
            {
                if let Some(path) = self.sheet("surface/approach") {
                    let src = (delta + Vector2i::new(1, -1)).to_vector2() * TILE;
                    c.draw_texture_rect_region(&path, dest, Self::cell_rect(src));
                }
            }
        }
        matches!(
            tile,
            Tile::Grass { .. }
                | Tile::Bog { .. }
                | Tile::Water { .. }
                | Tile::Tree { .. }
                | Tile::Boards { .. }
                | Tile::Crag { .. }
        )
    }

    /// What stands taller than its tile in the open country, as much of it
    /// as falls within an area, in pixels.
    pub(crate) fn growth(
        &self,
        c: &mut Gd<CanvasItem>,
        level: &dungeon_core::Level,
        pos: Vector2i,
        within: Rect2,
        tint: Color,
    ) {
        let tile = level.tile(pos.x, pos.y);
        if matches!(tile, Tile::Crag { .. }) && self.sheet("surface/crag").is_some() {
            let (x, y) = (pos.x, pos.y);
            let high = [(0, 0), (0, -1), (1, 0), (0, 1), (-1, 0)]
                .map(|(dx, dy)| storeys(level, x + dx, y + dy));
            for storey in 1..=high[0] {
                let up = Vector2::new(0., (storey - 1) as f32 * STOREY);
                let corner = pos.to_vector2() * TILE + Vector2::new(0., TILE - CRAG.y) - up;
                let source = crag_frame(&high, storey, pos);
                self.part_of(c, "surface/crag", source, corner, within, tint);
            }
            let row = if high[0] > 2 {
                Worn::HighRock
            } else {
                Worn::Rock
            };
            // The square has to be level, or a crack would run over an edge.
            if worn_look(row, x, y).is_some()
                && worn_square(x, y)
                    .iter()
                    .all(|&(x, y)| storeys(level, x, y) == high[0])
            {
                let up = Vector2::new(0., 4. + TILE - CRAG.y - (high[0] - 1) as f32 * STOREY);
                let top = pos.to_vector2() * TILE + up;
                self.worn(c, row, (x, y), top, within, tint);
            }
            if let Some(frame) = on_a_ledge(&high, x, y).and_then(growth_frame) {
                let corner = growth_corner(pos) - Vector2::new(0., high[0] as f32 * STOREY);
                self.part_of(c, "surface/growth", frame, corner, within, tint);
            }
            return;
        }
        if let Some(frame) = growth_frame(tile) {
            self.part_of(c, "surface/growth", frame, growth_corner(pos), within, tint);
        }
    }

    pub fn load() -> Self {
        let mut sprites = HashMap::new();
        for &(name, frame_width) in SPRITES {
            let path = format!("res://art/{name}.png");
            if !ResourceLoader::singleton().exists(&path) {
                continue;
            }
            if let Ok(texture) = try_load::<Texture2D>(&path) {
                sprites.insert(name, (texture, frame_width));
            }
        }
        Self {
            sprites,
            sheets: RefCell::default(),
            parts: RefCell::default(),
            figures: RefCell::default(),
        }
    }

    /// The first, standing frame of a creature's strip, for a picture
    /// such as the ending's.
    pub fn creature_still(&self, name: &str) -> Option<Gd<Texture2D>> {
        let sheet = self.sheet(&format!("creatures/{}", slug(name)))?;
        let side = sheet.get_height() as f32;
        let mut still = AtlasTexture::new_gd();
        still.set_atlas(&sheet);
        still.set_region(Rect2::new(Vector2::ZERO, Vector2::new(side, side)));
        Some(still.upcast())
    }

    /// The picture of the world after an ending, by its key.
    pub fn ending_picture(&self, key: &str) -> Option<Gd<Texture2D>> {
        self.sheet(&format!("endings/{key}"))
    }

    /// A sheet by its name: the one in the new style, where there is one
    /// and the options do not ask for the old art.
    pub(crate) fn sheet(&self, path: &str) -> Option<Gd<Texture2D>> {
        self.new_sheet(path)
            .or_else(|| self.stored(&format!("res://art/{path}.png")))
    }

    fn new_sheet(&self, path: &str) -> Option<Gd<Texture2D>> {
        if old_art() {
            return None;
        }
        self.stored(&format!("res://art/heroic/{path}.png"))
    }

    /// The sheet of a looter or of something they wear that looks to
    /// this side, and whether to mirror it. The new sheets have only the
    /// figure that looks right.
    fn sided(&self, sheet: &str, facing_right: bool) -> (String, bool) {
        let right = format!("{sheet}_d");
        if self.new_sheet(&right).is_some() {
            return (right, !facing_right);
        }
        let side = if facing_right { "d" } else { "a" };
        (format!("{sheet}_{side}"), false)
    }

    fn stored(&self, full: &str) -> Option<Gd<Texture2D>> {
        if let Some(known) = self.sheets.borrow().get(full) {
            return known.clone();
        }
        if full.contains(MADE) {
            let texture = full
                .strip_prefix("res://art/heroic/")
                .and_then(|p| p.strip_suffix(".png"))
                .and_then(|p| self.made(p));
            self.sheets
                .borrow_mut()
                .insert(full.to_string(), texture.clone());
            return texture;
        }
        // `items/robe_inv@red.png` is `items/robe_inv.png` in red, and
        // `items/vial_inv@7.png` is a vial with the seventh look in it.
        if let Some((plain, dye)) = full.strip_suffix(".png").and_then(|p| p.split_once('@')) {
            let texture = self.stored(&format!("{plain}.png")).and_then(|t| {
                if let Ok(look) = dye.parse() {
                    let ink = liquid(dungeon_core::potions::look_colour(look));
                    return recoloured(&t, &[(&LIQUID, &ink)]);
                }
                let dye = Dye::ALL.into_iter().find(|d| d.name() == dye)?;
                recoloured(&t, &[(&WOOL, cloth(dye))])
            });
            self.sheets
                .borrow_mut()
                .insert(full.to_string(), texture.clone());
            return texture;
        }
        let texture = if ResourceLoader::singleton().exists(full) {
            try_load::<Texture2D>(full).ok()
        } else {
            None
        };
        self.sheets
            .borrow_mut()
            .insert(full.to_string(), texture.clone());
        texture
    }

    /// One square frame of a generated strip over a cell, mirrored when
    /// the thing faces left.
    pub(crate) fn blit_sheet(
        &self,
        c: &mut Gd<CanvasItem>,
        path: &str,
        frame: u32,
        at: Vector2,
        mirrored: bool,
    ) -> bool {
        self.blit_sheet_tinted(c, path, frame, at, mirrored, Color::WHITE)
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sheet_tinted(
        &self,
        c: &mut Gd<CanvasItem>,
        path: &str,
        frame: u32,
        at: Vector2,
        mirrored: bool,
        tint: Color,
    ) -> bool {
        let Some(texture) = self.sheet(path) else {
            return false;
        };
        let side = texture.get_height() as f32;
        let count = (texture.get_width() as f32 / side).floor().max(1.0) as u32;
        let src = Rect2::new(
            Vector2::new(frame.min(count - 1) as f32 * side, 0.0),
            Vector2::splat(side),
        );
        // A rectangle of negative width draws its texture mirrored, in
        // the same place.
        let dest = if mirrored {
            Rect2::new(at, Vector2::new(-TILE, TILE))
        } else {
            Self::cell_rect(at)
        };
        c.draw_texture_rect_region_ex(&texture, dest, src)
            .modulate(tint)
            .done();
        true
    }

    /// A frame of a creature too large for its tile: it stands on the same
    /// ground as a man would and reaches over the edges.
    pub(crate) fn blit_large(
        &self,
        c: &mut Gd<CanvasItem>,
        path: &str,
        frame: u32,
        at: Vector2,
        mirrored: bool,
    ) -> bool {
        let Some(texture) = self.sheet(path) else {
            return false;
        };
        let side = texture.get_height() as f32;
        // Two pixels of a picture to one of a tile, as with all figures.
        let size = side / 2.;
        let src = Rect2::new(Vector2::new(frame as f32 * side, 0.), Vector2::splat(side));
        let corner = at + Vector2::new((TILE - size) / 2., TILE - size);
        let wide = if mirrored { -size } else { size };
        c.draw_texture_rect_region(&texture, Rect2::new(corner, Vector2::new(wide, size)), src);
        true
    }

    /// The looter down to the hips, for one who sits.
    pub(crate) fn player_seated(
        &self,
        c: &mut Gd<CanvasItem>,
        at: Vector2,
        facing_right: bool,
        frame: u32,
        sheets: &[&str],
        pose: Pose,
    ) {
        let Some(figure) = sheets.first() else {
            return;
        };
        let look = figure.strip_suffix("_bare").unwrap_or(figure);
        for (n, layer) in sheets.iter().enumerate() {
            let own = format!("{look}_{layer}");
            let name = if n > 0
                && !look.starts_with(MADE)
                && self.new_sheet(&format!("player/{own}_d")).is_some()
            {
                own.as_str()
            } else {
                layer
            };
            let (path, mirrored, frame) = if pose == Pose::Strike {
                (format!("player/{name}_act"), !facing_right, 0)
            } else {
                let (path, mirrored) = self.sided(&format!("player/{name}"), facing_right);
                (path, mirrored, frame % 6)
            };
            let Some(texture) = self.sheet(&path) else {
                continue;
            };
            let side = texture.get_height() as f32;
            let height = seated_height(layer);
            let src = Rect2::new(
                Vector2::new(frame as f32 * side, 0.),
                Vector2::new(side, side * height),
            );
            let wide = if mirrored { -TILE } else { TILE };
            c.draw_texture_rect_region(
                &texture,
                Rect2::new(at, Vector2::new(wide, TILE * height)),
                src,
            );
        }
    }

    /// A looter who died and got up: their own figure, with the colour
    /// gone out of it.
    pub fn risen_looter(
        &self,
        c: &mut Gd<CanvasItem>,
        at: Vector2,
        facing_right: bool,
        frame: u32,
        look: Option<&str>,
        striking: bool,
    ) -> bool {
        let look = look.unwrap_or("wanderer");
        let pallid = Color::from_rgba(0.58, 0.76, 0.68, 1.0);
        if striking {
            return self.blit_sheet_tinted(
                c,
                &format!("player/{look}_act"),
                0,
                at,
                !facing_right,
                pallid,
            );
        }
        let (sheet, mirrored) = self.sided(&format!("player/{look}"), facing_right);
        // The dead move at half the pace of the living.
        self.blit_sheet_tinted(c, &sheet, (frame / 2) % 6, at, mirrored, pallid)
    }

    /// The buyer from the red tent, where she fell.
    pub fn her_body(&self, c: &mut Gd<CanvasItem>, at: Vector2) -> bool {
        self.blit_sheet(c, "creatures/blood_sorceress", 3, at, false)
    }

    /// A dead animal where it fell, brighter under the pointer.
    pub fn carcass(
        &self,
        c: &mut Gd<CanvasItem>,
        what: Carcass,
        highlight: bool,
        at: Vector2,
        mirrored: bool,
    ) -> bool {
        let tint = if highlight {
            Color::from_rgb(1.35, 1.3, 1.2)
        } else {
            Color::WHITE
        };
        self.blit_sheet_tinted(c, carcass_sheet(what), 3, at, mirrored, tint)
    }

    /// What the looter has put up in the open country: a fire or the ash of
    /// one, a snare set or sprung, a trap for fish empty or not (each `live`
    /// or not), or a lean-to, whose foot is the bottom of its tile.
    pub fn raised(
        &self,
        c: &mut Gd<CanvasItem>,
        what: Raised,
        live: bool,
        highlight: bool,
        beat: u32,
        at: Vector2,
    ) -> bool {
        match what {
            Raised::Fire => {
                let frame = if live { 12 + beat % 2 } else { 14 };
                self.blit_sheet(c, "surface/features", frame, at, false)
            }
            Raised::Snare => {
                let frame = u32::from(!live) + 2 * u32::from(highlight);
                self.blit_sheet(c, "surface/snare", frame, at, false)
            }
            Raised::Withy => {
                let frame = u32::from(!live) * (1 + beat % 2) + 3 * u32::from(highlight);
                self.blit_sheet(c, "surface/withy", frame, at, false)
            }
            Raised::LeanTo => {
                let Some(sheet) = self.sheet("surface/raised") else {
                    return false;
                };
                const SIZE: Vector2 = Vector2::new(64., 56.);
                let corner = at + Vector2::new((TILE - SIZE.x) / 2., TILE - SIZE.y);
                let source = Vector2::new(highlight as u32 as f32 * SIZE.x, 0.);
                c.draw_texture_rect_region(
                    &sheet,
                    Rect2::new(corner, SIZE),
                    Rect2::new(source, SIZE),
                );
                true
            }
        }
    }

    /// A wild animal with its nose in the grass.
    pub fn feeding(
        &self,
        c: &mut Gd<CanvasItem>,
        name: &str,
        at: Vector2,
        facing_right: bool,
    ) -> bool {
        self.blit_sheet(c, &format!("creatures/{name}"), 4, at, !facing_right)
    }

    /// The two who died over the castle gate, as they were found.
    pub fn fallen(
        &self,
        c: &mut Gd<CanvasItem>,
        who: Fallen,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        self.blit_sheet(c, fallen_sheet(who), highlight as u32, at, false)
    }

    /// A small place of the open country. The tile it stands on is the
    /// middle of the foot of its frame.
    pub fn spot(&self, c: &mut Gd<CanvasItem>, spot: Spot, highlight: bool, at: Vector2) -> bool {
        let Some(sheet) = self.sheet("surface/spots") else {
            return false;
        };
        let source = Rect2::new(
            Vector2::new(spot as u32 as f32, f32::from(u8::from(highlight))) * SPOT,
            SPOT,
        );
        let corner = at + Vector2::new((TILE - SPOT.x) / 2., TILE - SPOT.y);
        c.draw_texture_rect_region(&sheet, Rect2::new(corner, SPOT), source);
        true
    }

    /// Whoever a job of the village leads to, as they are found.
    pub fn sought(
        &self,
        c: &mut Gd<CanvasItem>,
        who: Sought,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        self.blit_sheet(c, sought_sheet(who), highlight as u32, at, false)
    }

    /// The people below and what stands in their two rooms. `beat` moves
    /// those who breathe, and those who do not are lit under the pointer.
    pub fn dweller(
        &self,
        c: &mut Gd<CanvasItem>,
        who: Dweller,
        beat: u32,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        let sheet = dweller_sheet(who);
        if who.talks() {
            // Now and then one lifts what is in their hand.
            let pose = if beat.is_multiple_of(13) { 2 } else { beat % 2 };
            self.blit_sheet(c, sheet, pose, at, false)
        } else {
            self.sheet_pair(c, sheet, 0, highlight, at)
        }
    }

    /// A looter who gave the barrows up: their own sheet, standing, the
    /// colour gone a little out of them.
    pub fn old_hand(&self, c: &mut Gd<CanvasItem>, at: Vector2, look: Option<&str>) -> bool {
        let look = look.unwrap_or("wanderer");
        let faded = Color::from_rgba(0.86, 0.84, 0.80, 1.0);
        self.blit_sheet_tinted(c, &format!("camp/seated_{look}"), 0, at, false, faded)
    }

    /// A creature from the generated set: two idle frames, one striking,
    /// one fallen. `name` is `ActorKind::name()`.
    pub fn creature(
        &self,
        c: &mut Gd<CanvasItem>,
        name: &str,
        pose: Pose,
        at: Vector2,
        facing_right: bool,
    ) -> bool {
        let path = format!("creatures/{}", slug(name));
        self.blit_sheet(c, &path, pose as u32, at, !facing_right)
    }

    /// The Wyrm, `WYRM_TILES` large, on its feet or, with the beat of its
    /// breath, asleep. It is drawn a tile at a time: `seen` says whether
    /// the looter sees the tile so many across and up from its feet, and
    /// what stands over the rest is a shape in the dark.
    pub fn wyrm(
        &self,
        c: &mut Gd<CanvasItem>,
        pose: Pose,
        asleep: Option<u32>,
        at: Vector2,
        facing_right: bool,
        seen: impl Fn(i32, i32) -> bool,
    ) -> bool {
        let (path, frame) = match asleep {
            Some(beat) => ("creatures/lich_dragon_asleep", beat % 2),
            None => ("creatures/lich_dragon", pose as u32),
        };
        let Some(texture) = self.sheet(path) else {
            return false;
        };
        let side = texture.get_height() as f32;
        let part = side / WYRM_TILES as f32;
        for row in 0..WYRM_TILES {
            for column in 0..WYRM_TILES {
                let (across, up) = (column - WYRM_TILES / 2, WYRM_TILES - 1 - row);
                let from = if facing_right {
                    column
                } else {
                    WYRM_TILES - 1 - column
                };
                let src = Rect2::new(
                    Vector2::new(frame as f32 * side + from as f32 * part, row as f32 * part),
                    Vector2::splat(part),
                );
                let corner = at + Vector2::new(across as f32, -up as f32) * TILE;
                let width = if facing_right { TILE } else { -TILE };
                let tint = if seen(across, up) {
                    Color::WHITE
                } else {
                    Color::from_rgb(0.15, 0.16, 0.22)
                };
                c.draw_texture_rect_region_ex(
                    &texture,
                    Rect2::new(corner, Vector2::new(width, TILE)),
                    src,
                )
                .modulate(tint)
                .done();
            }
        }
        true
    }

    /// The ghost that follows: its sprite, thin enough to see the stone
    /// through, thinner as `alpha` falls.
    pub fn ghost(
        &self,
        c: &mut Gd<CanvasItem>,
        ghost: dungeon_core::voices::Apparition,
        at: Vector2,
        alpha: f32,
        mirror: bool,
    ) -> bool {
        // A cool tint keeps the apparition out of the torch's warm
        // lighting pass, even when it crosses a bright tile.
        let tint = Color::from_rgba(0.96, 1., 1., alpha);
        if let Some(bg) = ghost.background.filter(|_| ghost.pose == 0) {
            let shade = Color::from_rgba(0.47, 0.59, 1., alpha * 0.76);
            let look = crate::figure::in_kit(&Look::of(Some(bg)), Some(bg));
            let bare = if look.starts_with(MADE) {
                self.blit_sheet_tinted(c, &format!("player/{look}_d"), 0, at, mirror, shade)
            } else {
                self.blit_sheet_tinted(c, "player/whisperer_fallen", bg as u32, at, mirror, tint)
            };
            if let Some(layer) = ghost.weapon.and_then(|k| crate::game::held_sheet(k, false)) {
                let (sheet, mirrored) = self.sided(&format!("player/held_{layer}"), !mirror);
                self.blit_sheet_tinted(c, &sheet, 0, at, mirrored, shade);
            }
            return bare;
        }
        self.blit_sheet_tinted(
            c,
            &format!("creatures/{}", ghost.era.sheet()),
            ghost.pose,
            at,
            mirror,
            tint,
        )
    }

    /// The bright patch of grave mold over whatever it grows on.
    pub fn mold(&self, c: &mut Gd<CanvasItem>, at: Vector2) -> bool {
        self.blit_sheet(c, "creatures/grave_mold", 0, at, false)
    }

    /// Draws one frame of a sprite stretched over `dest`. A frame past the
    /// end of the strip falls back to the last one.
    fn blit(&self, c: &mut Gd<CanvasItem>, name: &str, frame: u32, dest: Rect2) -> bool {
        let Some((texture, frame_width)) = self.sprites.get(name) else {
            return false;
        };
        let count = (texture.get_width() as f32 / frame_width).floor().max(1.0) as u32;
        let frame = frame.min(count - 1);
        let src = Rect2::new(
            Vector2::new(frame as f32 * frame_width, 0.0),
            Vector2::new(*frame_width, texture.get_height() as f32),
        );
        c.draw_texture_rect_region(texture, dest, src);
        true
    }

    /// Like `blit`, but keeps the sprite's proportions and centres it.
    fn blit_fitted(&self, c: &mut Gd<CanvasItem>, name: &str, frame: u32, area: Rect2) -> bool {
        let Some((texture, frame_width)) = self.sprites.get(name) else {
            return false;
        };
        let size = Vector2::new(*frame_width, texture.get_height() as f32);
        let scale = (area.size.x / size.x).min(area.size.y / size.y);
        let fitted = size * scale;
        self.blit(
            c,
            name,
            frame,
            Rect2::new(area.position + (area.size - fitted) / 2.0, fitted),
        )
    }

    fn cell_rect(at: Vector2) -> Rect2 {
        Rect2::new(at, Vector2::splat(TILE))
    }

    /// `door_closed` picks the shut look for a doorway.
    /// `set` names the tileset of a maze district, which is laid out as
    /// the old wall strip is.
    pub fn tile(
        &self,
        c: &mut Gd<CanvasItem>,
        tile: Tile,
        door_closed: bool,
        set: Option<&str>,
        at: Vector2,
    ) -> bool {
        if let Some(set) = set {
            let frame = match tile {
                Tile::Doorway => Some(if door_closed { 14 } else { 13 }),
                Tile::StoneFloor { .. } | Tile::Wall(_) | Tile::StairsDown | Tile::StairsUp => {
                    Some(tile.legacy_id() - 10)
                }
                Tile::Pillar => Some(0),
                _ => None,
            };
            if let Some(frame) = frame {
                if self.blit_sheet(c, &format!("tiles/{set}"), frame, at, false) {
                    if tile == Tile::Pillar
                        && !self.blit_sheet(c, "structures/pillar", 0, at, false)
                    {
                        crate::paint::pillar(c, at);
                    }
                    return true;
                }
            }
        }
        let dest = Self::cell_rect(at);
        match tile {
            Tile::Void => false,
            Tile::Path => {
                // Trodden earth over the grass, two looks in a checker.
                let cell = at / TILE;
                let look = (cell.x as i32 + cell.y as i32).rem_euclid(2) as u32;
                self.blit(c, "spr_grass_new", look, dest);
                self.blit_sheet(c, "surface/features", 7 + look, at, false)
            }
            Tile::Grass { variant } => self.blit(c, "spr_grass_new", variant as u32 % 32, dest),
            Tile::Mound(piece) => {
                // The corner pieces of the mound are see-through.
                self.blit(c, "spr_grass_new", piece as u32 % 21, dest);
                self.blit(c, "spr_barrows_tileset_2", piece as u32, dest)
            }
            Tile::Bog { variant } => {
                self.blit(c, "spr_grass_new", variant as u32, dest);
                self.blit_sheet(c, "surface/features", 4 + variant as u32 % 2, at, false)
            }
            // The logs themselves are laid with what lies low (`flora.rs`).
            Tile::Boards { .. } => self.blit_sheet(c, "surface/features", 4, at, false),
            // Water lies still, in two looks set in a checker.
            Tile::Water { deep } => {
                let cell = at / TILE;
                let look = (cell.x as i32 + cell.y as i32).rem_euclid(2) as u32;
                self.blit_sheet(c, "tiles/special", deep as u32 * 2 + look, at, false)
            }
            // Bare dug earth: the eighth of the special floors.
            Tile::EarthFloor => self.blit_sheet(c, "tiles/special", 6, at, false),
            // In the barrows a pillar is one of the old builders' upright
            // stones, nine looks picked by where it stands.
            Tile::Pillar => {
                let done = self.blit(c, "spr_wall_tileset", 0, dest);
                let look = Self::look_at(at, 9);
                if done
                    && !self.chamber_cell(c, "upright_stones", look as i32 % 3, look as i32 / 3, at)
                    && !self.blit_sheet(c, "structures/pillar", 0, at, false)
                {
                    crate::paint::pillar(c, at);
                }
                done
            }
            // The wall strip is laid out in the old tile numbers, from 10.
            Tile::Doorway => self.blit(
                c,
                "spr_wall_tileset",
                if door_closed { 14 } else { 13 },
                dest,
            ),
            other => self.blit(c, "spr_wall_tileset", other.legacy_id() - 10, dest),
        }
    }

    /// One of `looks` looks for the cell drawn at `at`, the same each time
    /// it is drawn and scattered so that neighbours seldom match.
    fn look_at(at: Vector2, looks: u32) -> u32 {
        let (x, y) = ((at.x / TILE) as i64, (at.y / TILE) as i64);
        let h = (x * 73_856_093) ^ (y * 19_349_663);
        (h.rem_euclid(looks as i64)) as u32
    }

    /// The old builders' dry-stone pieces laid over a wall of the barrows
    /// (never the maze districts, which have their own sets): the end of
    /// a wall that pokes out into the open is capped with one of the wall
    /// ends, and a straight wall with open ground below it shows its run
    /// of facing stones. `open` says which neighbours are open ground,
    /// north, east, south, west; `wall` which are walls.
    pub fn dress_wall(
        &self,
        c: &mut Gd<CanvasItem>,
        open: [bool; 4],
        wall: [bool; 4],
        at: Vector2,
    ) -> bool {
        let [n, e, s, w] = open;
        let [wn, we, ws, ww] = wall;
        // A wall end: open both sides, wall on one end only.
        if e && w && (wn != ws) && (n || s) {
            let look = Self::look_at(at, 12) as i32;
            return self.chamber_cell(c, "wall_ends", look, 0, at);
        }
        // Facing stones: a straight run with the open ground below.
        if s && !n && we && ww {
            let half = ((at.x / TILE) as i32).rem_euclid(2);
            return self.chamber_cell(c, "facing_stones", half, 0, at);
        }
        false
    }

    /// One frame of a sheet whose frames come in pairs, plain and then
    /// highlighted: `pair` counts the pairs. False when the sheet is
    /// not there.
    pub fn sheet_pair(
        &self,
        c: &mut Gd<CanvasItem>,
        path: &str,
        pair: u32,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        self.blit_sheet(c, path, pair * 2 + highlight as u32, at, false)
    }

    /// Frames come in pairs: plain, then highlighted. `laden` says
    /// whether anything lies on or in it.
    pub fn structure(
        &self,
        c: &mut Gd<CanvasItem>,
        st: &Structure,
        laden: bool,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        // Work shows on the thing worked at: untouched, begun, well on.
        let begun = st.work_done > 0;
        let half = st.progress().is_some_and(|p| p >= 0.5);
        let opened = st.state == OpenState::Open;
        let staged = |path: &str, state: u32| -> (String, u32) { (path.to_string(), state) };
        let (name, has_open_frames) = match st.kind {
            StructureKind::Statue if st.container.is_none() => ("spr_statue", false),
            StructureKind::Chest => ("spr_chest", true),
            StructureKind::Sarcophagus if opened => {
                return self.blit_sheet(
                    c,
                    "structures/sarcophagus_open",
                    highlight as u32,
                    at,
                    false,
                );
            }
            StructureKind::Sarcophagus => ("spr_sarcophagus", false),
            StructureKind::Door => ("spr_door", true),
            other => {
                let (path, state) = match other {
                    StructureKind::Statue => staged("structures/statue_necklace", !laden as u32),
                    StructureKind::Urn => staged("structures/urn", 0),
                    StructureKind::Coffin => staged("structures/coffin", opened as u32),
                    // Two stone beds from one block, and her plank coffin
                    // on the moor. `broken` is hers, taken to with a pick.
                    StructureKind::Bridal(bed) => {
                        let state = match bed {
                            Bed::His => opened as u32,
                            Bed::Hers if st.broken => 4,
                            Bed::Hers => 2 + opened as u32,
                            Bed::Planks if opened => 5,
                            Bed::Planks => {
                                return self.blit_sheet(
                                    c,
                                    "structures/coffin",
                                    highlight as u32,
                                    at,
                                    false,
                                )
                            }
                        };
                        staged("structures/bridal", state)
                    }
                    StructureKind::Niche => staged("structures/niche_wall", opened as u32),
                    StructureKind::Altar => staged("structures/altar", laden as u32),
                    StructureKind::OfferingTable => {
                        staged("structures/offering_table", laden as u32)
                    }
                    StructureKind::Plinth => staged("structures/plinth", laden as u32),
                    StructureKind::Remains => staged("structures/remains", !laden as u32),
                    StructureKind::DeadLooter => staged("structures/dead_looter", 0),
                    StructureKind::Grave => staged("structures/grave", 0),
                    StructureKind::DiggersTip(_) => staged("structures/diggers_tip", 0),
                    // Set hard once its work is done and put away.
                    StructureKind::KeepersSeal => {
                        staged("structures/keepers_seal", (st.work_total == 0) as u32)
                    }
                    // Split and shoved off the stair once the way down opens.
                    StructureKind::DeepSeal => staged("structures/deep_seal", opened as u32),
                    // Whole, or a stump; the anchor bound, or snapped.
                    StructureKind::MarkedPillar => {
                        staged("structures/marked_pillar", opened as u32)
                    }
                    StructureKind::RiteAnchor => staged("structures/rite_anchor", opened as u32),
                    StructureKind::Chains => staged("structures/chains", opened as u32),
                    StructureKind::Capstone => {
                        staged("obstacles/capstone", if opened { 2 } else { begun as u32 })
                    }
                    StructureKind::BuriedEntrance => staged(
                        "obstacles/buried_entrance",
                        if opened { 2 } else { half as u32 },
                    ),
                    StructureKind::BrickedWall => staged(
                        "obstacles/bricked_wall",
                        if opened {
                            3
                        } else if half {
                            2
                        } else {
                            begun as u32
                        },
                    ),
                    StructureKind::Rubble => {
                        staged("obstacles/rubble", if opened { 2 } else { half as u32 })
                    }
                    StructureKind::Portcullis => staged(
                        "obstacles/portcullis",
                        if opened { 2 } else { begun as u32 },
                    ),
                    StructureKind::VaultGate => staged(
                        "obstacles/portcullis",
                        if opened { 2 } else { begun as u32 },
                    ),
                    // `laden` says which carving the door carries: an
                    // altar, or else a closed eye.
                    StructureKind::VaultSeal => staged(
                        "structures/vault_seal",
                        if opened { 2 } else { !laden as u32 },
                    ),
                    // And for a lever, whether it is down.
                    StructureKind::Lever => staged("structures/lever", laden as u32),
                    StructureKind::Fresco => staged("structures/fresco", 0),
                    StructureKind::Tablet => staged("structures/inscription", 0),
                    StructureKind::Brazier => {
                        let flame = 1 + ((st.pos.x + st.pos.y) & 1) as u32;
                        staged("structures/brazier", if opened { flame } else { 0 })
                    }
                    StructureKind::Dressing(Dressing::Bones) => staged(
                        "structures/bones",
                        (st.pos.x + st.pos.y).rem_euclid(3) as u32,
                    ),
                    StructureKind::Dressing(Dressing::Candles) => staged("structures/candles", 0),
                    StructureKind::Dressing(Dressing::Web) => staged("structures/web", 0),
                    StructureKind::Dressing(Dressing::Hoard) => staged(
                        "structures/hoard",
                        (st.pos.x + 2 * st.pos.y).rem_euclid(3) as u32,
                    ),
                    StructureKind::Dressing(Dressing::OldShaft) => {
                        staged("structures/old_shaft", 0)
                    }
                    StructureKind::Dressing(Dressing::OrganJars) => {
                        staged("structures/organ_jars", opened as u32)
                    }
                    // Plain frames, no highlighted twin.
                    StructureKind::Scenery(Scenery::Herb(plant)) => {
                        return self.blit_sheet(c, "surface/herbs", plant as u32, at, false);
                    }
                    StructureKind::Scenery(scenery) => {
                        let feature = match scenery {
                            Scenery::DeadTree => Some(Self::look_at(at, 3)),
                            Scenery::Bush => Some(3),
                            Scenery::StandingStone => Some(4),
                            Scenery::CarvedStone => Some(5),
                            Scenery::Reeds | Scenery::Herb(_) => None,
                        };
                        if feature.is_some_and(|frame| {
                            self.blit_sheet(c, "surface/landmarks", frame, at, false)
                        }) {
                            return true;
                        }
                        let frame = match scenery {
                            Scenery::StandingStone => 0,
                            Scenery::CarvedStone => 1,
                            Scenery::Reeds | Scenery::Herb(_) => 6,
                            Scenery::Bush => 9,
                            Scenery::DeadTree => 10,
                        };
                        return self.blit_sheet(c, "surface/features", frame, at, false);
                    }
                    StructureKind::MarkerStones => {
                        return self.blit_sheet(c, "surface/features", 2, at, false);
                    }
                    StructureKind::SecretDoor => {
                        return self.old_thing(c, "spr_door", highlight as u32, at);
                    }
                    StructureKind::Throne => staged("structures/throne", 0),
                    StructureKind::Flagstone => staged("structures/flagstone", opened as u32),
                    // A post under a cracked lintel, leaning once worked at.
                    StructureKind::CeilingProp => staged("structures/ceiling_prop", begun as u32),
                    // Dropped in the doorway, or drawn up into the lintel.
                    StructureKind::Slab => staged("structures/slab", opened as u32),
                    // Whole in its hollow, or broken.
                    StructureKind::Phylactery => staged("structures/phylactery", opened as u32),
                    // Outside a puzzle (a tomb's verse, say) a carving is
                    // words cut in stone; a turning statue faces down.
                    StructureKind::Carving => staged("structures/inscription", 0),
                    StructureKind::PivotStatue => staged("structures/statue_turned", 0),
                    StructureKind::Mosaic => staged("structures/mosaic", 0),
                    StructureKind::BronzeEar => staged("structures/bronze_ear", 0),
                    StructureKind::Reliquary => staged("structures/reliquary", opened as u32),
                    // Open once the hall is answered: every beam level.
                    StructureKind::Scales => staged("structures/scales", opened as u32),
                    StructureKind::Shaft => staged("obstacles/shaft", st.rope.is_some() as u32),
                    // The foot of a shaft is bare floor; a rope hanging
                    // into it is drawn by the caller, who knows of it.
                    StructureKind::ShaftFoot => return true,
                    // The camp's own and the people below, drawn by
                    // `camp_thing`, `old_hand` and `dweller`, what stands
                    // in the open country (landmarks.rs), the pits the first
                    // dead lie in (graves.rs), and the four
                    // drawn above.
                    StructureKind::CampFolk(_)
                    | StructureKind::OldHand(_)
                    | StructureKind::Dweller(_)
                    | StructureKind::Fallen(_)
                    | StructureKind::Sought(_)
                    | StructureKind::Carcass(_)
                    | StructureKind::Landmark(_)
                    | StructureKind::PitGrave
                    | StructureKind::Raised(_)
                    | StructureKind::Spot(_)
                    | StructureKind::Home(_)
                    | StructureKind::Building(_)
                    | StructureKind::BuildingPart
                    | StructureKind::Prop(_)
                    | StructureKind::Signpost
                    | StructureKind::Chest
                    | StructureKind::Sarcophagus
                    | StructureKind::Door => return true,
                };
                return self.blit_sheet(c, &path, state * 2 + highlight as u32, at, false);
            }
        };
        let open = has_open_frames && st.state == OpenState::Open;
        self.old_thing(c, name, open as u32 * 2 + highlight as u32, at)
    }

    /// One of the first sprites, or what has taken its place.
    fn old_thing(&self, c: &mut Gd<CanvasItem>, name: &str, frame: u32, at: Vector2) -> bool {
        if self.new_sheet(name).is_some() {
            return self.blit_sheet(c, name, frame, at, false);
        }
        self.blit(c, name, frame, Self::cell_rect(at))
    }

    pub(crate) fn trader_sheet(trader: Trader, world: &dungeon_core::World) -> &'static str {
        match trader {
            Trader::Fence => "creatures/fence",
            Trader::Smith => "creatures/smith",
            Trader::Outfitter => "creatures/outfitter",
            Trader::Keeper => "creatures/alehouse_keeper",
            Trader::Diggers => "creatures/old_digger",
            Trader::Bonesetter => "creatures/bonesetter",
            Trader::Witch => "creatures/hedge_witch",
            Trader::Hiring => "creatures/hireling",
            Trader::Patron if world.story().has("buyer_unveils") => "creatures/unveiled_buyer",
            Trader::Patron => "creatures/veiled_buyer",
            Trader::Keepers => "creatures/sealkeeper",
            Trader::Collector => "creatures/figurine_collector",
            Trader::Goldsmith => "creatures/goldsmith",
            Trader::Farrier => "village/farrier",
            Trader::Alewife => "village/alewife",
        }
    }

    /// The camp's people, its small furniture and the signpost. `frame`
    /// runs with the clock. `None` for anything that is not of the camp.
    pub fn camp_thing(
        &self,
        c: &mut Gd<CanvasItem>,
        kind: StructureKind,
        frame: u32,
        at: Vector2,
        world: &dungeon_core::World,
    ) -> Option<bool> {
        Some(match kind {
            StructureKind::CampFolk(trader) => {
                let sheet = Self::trader_sheet(trader, world);
                if matches!(trader, Trader::Collector | Trader::Goldsmith) {
                    if let Some(rugs) = self.sheet("camp/market") {
                        let x = if trader == Trader::Collector {
                            0.
                        } else {
                            128.
                        };
                        c.draw_texture_rect_region(
                            &rugs,
                            Rect2::new(
                                at - Vector2::RIGHT * (TILE / 2.),
                                Vector2::new(2. * TILE, TILE),
                            ),
                            Rect2::new(Vector2::new(x, 0.), Vector2::new(128., 64.)),
                        );
                    }
                }
                // Each keeps their own time, and now and then makes
                // the gesture of their trade.
                let beat = frame / 2 + trader as u32 * 3;
                let pose = if beat.is_multiple_of(11) { 2 } else { beat % 2 };
                self.blit_sheet(c, sheet, pose, at, false)
            }
            StructureKind::Prop(prop) => match prop {
                Prop::Campfire => self.blit_sheet(c, "surface/features", 12 + frame % 2, at, false),
                Prop::Lantern => self.blit_sheet(c, "camp/props", 7 + (frame / 2) % 2, at, false),
                other if other as u8 > Prop::Campfire as u8 => {
                    self.camp_clutter(c, other, frame, at, world)
                }
                other => {
                    // camp_timber.py draws only the posts and furniture.
                    // The original strip still supplies the rest and the old style.
                    let (original, timber) = match other {
                        Prop::PalisadeH => (0, Some(0)),
                        Prop::PalisadeV => (1, Some(1)),
                        Prop::PalisadeCorner => (2, Some(2)),
                        Prop::Anvil => (3, None),
                        Prop::Barrel => (4, None),
                        Prop::Crates => (5, None),
                        Prop::Sacks => (6, None),
                        Prop::Bench => (9, Some(3)),
                        Prop::Well => (10, Some(4)),
                        Prop::HitchingPost => (11, Some(5)),
                        _ => return Some(false),
                    };
                    (!old_art()
                        && timber.is_some_and(|n| self.blit_sheet(c, "timber", n, at, false)))
                        || self.blit_sheet(c, "camp/props", original, at, false)
                }
            },
            StructureKind::Signpost => self.blit_sheet(c, "surface/features", 11, at, false),
            // A building is drawn whole, over its four cells, after the
            // ground is down.
            StructureKind::Building(_) | StructureKind::BuildingPart => true,
            _ => return None,
        })
    }

    /// A trap the looter has found, as it stands: set, sprung or open.
    pub fn trap(&self, c: &mut Gd<CanvasItem>, trap: &Trap, highlight: bool, at: Vector2) -> bool {
        let gone_off = trap.sprung as u32;
        let (path, state) = match trap.kind {
            TrapKind::Pit | TrapKind::LiddedPit if trap.sprung => {
                ("obstacles/pit", if trap.lid_shut { 3 } else { 0 })
            }
            TrapKind::SpikedPit if trap.sprung => ("obstacles/pit", 2),
            TrapKind::Pit | TrapKind::SpikedPit | TrapKind::LiddedPit | TrapKind::Block => {
                ("obstacles/traps", 1)
            }
            TrapKind::Blade => ("obstacles/traps", 2),
            TrapKind::Spears => ("obstacles/traps", 4 + gone_off),
            TrapKind::Darts | TrapKind::Crossbow => ("obstacles/traps", 6 + gone_off),
            // A flagstone that gives underfoot, whatever it lets loose.
            TrapKind::ChokingGas | TrapKind::SleepingGas | TrapKind::PanicGas | TrapKind::Water => {
                ("obstacles/traps", 8 + gone_off)
            }
            TrapKind::Slab => ("obstacles/traps", 10 + gone_off),
            TrapKind::Ward => ("obstacles/traps", 12 + gone_off),
            // Drawn by `engines.rs`, which knows how far they have got.
            TrapKind::Pendulum
            | TrapKind::RollingStone
            | TrapKind::Volley
            | TrapKind::GraveFire
            | TrapKind::Cracked
            | TrapKind::OilFlint => return false,
        };
        self.blit_sheet(c, path, state * 2 + highlight as u32, at, false)
    }

    /// The rope hanging down to the foot of a shaft.
    pub fn rope_from_above(&self, c: &mut Gd<CanvasItem>, highlight: bool, at: Vector2) -> bool {
        self.blit_sheet(c, "obstacles/rope_up", highlight as u32, at, false)
    }

    /// The way into a mound as it is found: 0 open, 1 sealed, 2 buried,
    /// 3 plundered, 4 collapsed, 5 dug out.
    /// Whether there is a picture of a mound's mouth to draw.
    pub fn has_mound_mouth(&self) -> bool {
        self.sheet("surface/thresholds").is_some() || self.sheet("surface/mound_entrance").is_some()
    }

    pub fn mound_entrance(&self, c: &mut Gd<CanvasItem>, look: u32, at: Vector2) -> bool {
        self.blit(c, "spr_grass_new", 0, Self::cell_rect(at));
        self.blit_sheet(c, "surface/mound_entrance", look, at, false)
    }

    /// One cell of a chamber that is drawn whole from one picture. The
    /// pictures are twice the size of the tiles, 64 px to the cell.
    pub fn chamber_cell(
        &self,
        c: &mut Gd<CanvasItem>,
        file: &str,
        column: i32,
        row: i32,
        at: Vector2,
    ) -> bool {
        let Some(texture) = self.sheet(&format!("chambers/{file}")) else {
            return false;
        };
        let src = Rect2::new(
            Vector2::new(column as f32, row as f32) * 64.0,
            Vector2::splat(64.0),
        );
        c.draw_texture_rect_region(&texture, Self::cell_rect(at), src);
        true
    }

    /// The file of an item's picture: the one for what it is made of
    /// where the set has one (`ring_gold`), else the plain one (`ring`).
    fn item_file(&self, item: &Item, ending: &str) -> String {
        let plain = item_slug(item);
        if let Some(make) = item.make {
            let made = format!("items/{plain}_{}{ending}", make.name());
            if self.sheet(&made).is_some() {
                return made;
            }
        }
        if let Some(c) = item.contents() {
            return format!("items/{plain}{ending}@{}", c.look);
        }
        match item.dye() {
            Some(dye) => format!("items/{plain}{ending}@{}", dye.name()),
            None => format!("items/{plain}{ending}"),
        }
    }

    pub fn ground_item(
        &self,
        c: &mut Gd<CanvasItem>,
        item: &Item,
        highlight: bool,
        at: Vector2,
    ) -> bool {
        let name = match item.kind {
            ItemKind::Sword => "spr_i_sword",
            ItemKind::Torch => "spr_i_torch",
            ItemKind::ChainmailCoat => "spr_i_arm_chainmail_2",
            ItemKind::Bag => "spr_i_bag",
            _ => {
                let path = self.item_file(item, "");
                return self.blit_sheet(c, &path, highlight as u32, at, false);
            }
        };
        self.blit(c, name, highlight as u32, Self::cell_rect(at))
    }

    // Each column in ui/kit has a compact silhouette for a hand, belt
    // or floor cell. Three also have an upright drawing for long grids.
    fn kit_icon(&self, c: &mut Gd<CanvasItem>, kind: ItemKind, area: Rect2) -> bool {
        use ItemKind::*;
        let Some(frame) = kit_frame(kind) else {
            return false;
        };
        let tall = area.size.y > area.size.x * 1.6;
        if tall && !matches!(kind, Dagger | Sword | Torch) {
            return false;
        }
        let Some(sheet) = self.sheet("ui/kit") else {
            return false;
        };
        let (top, height) = if tall { (32., 96.) } else { (0., 32.) };
        let src = crate::front::rect(frame as f32 * 32., top, 32., height);
        let side = (area.size.x.min(area.size.y) / 32.).floor().max(1.) * 32.;
        let size = if tall {
            area.size
        } else {
            Vector2::splat(side.min(area.size.x.min(area.size.y)))
        };
        c.draw_texture_rect_region(
            &sheet,
            Rect2::new((area.center() - size * 0.5).round(), size),
            src,
        );
        true
    }

    pub fn inventory_item(&self, c: &mut Gd<CanvasItem>, item: &Item, area: Rect2) -> bool {
        if self.kit_icon(c, item.kind, area) {
            return true;
        }
        let name = match item.kind {
            ItemKind::Sword => "spr_i_sword_inv",
            ItemKind::Torch => "spr_i_torch_inv",
            ItemKind::ChainmailCoat => "spr_i_arm_chainmail_inv",
            ItemKind::Bag => "spr_i_bag",
            _ => {
                let path = self.item_file(item, "_inv");
                let Some(texture) = self.sheet(&path) else {
                    return false;
                };
                let size = texture.get_size();
                let scale = (area.size.x / size.x).min(area.size.y / size.y);
                // Whole steps keep the pixels square when there is room.
                let scale = if scale >= 1.0 { scale.floor() } else { scale };
                let fitted = size * scale;
                c.draw_texture_rect(
                    &texture,
                    Rect2::new(area.position + (area.size - fitted) / 2.0, fitted),
                    false,
                );
                return true;
            }
        };
        self.blit_fitted(c, name, 0, area)
    }

    /// The looter: six idle frames facing each way, and a sheet with
    /// one frame striking and one fallen, by the background they were
    /// made with. Blank slates wear the wanderer's hood.
    pub fn player(
        &self,
        c: &mut Gd<CanvasItem>,
        at: Vector2,
        facing_right: bool,
        frame: u32,
        look: Option<&str>,
        pose: Pose,
    ) -> bool {
        let look = look.unwrap_or("wanderer");
        let drawn = match pose {
            Pose::Strike => self.blit_sheet(c, &format!("player/{look}_act"), 0, at, !facing_right),
            Pose::Fallen => self.blit_sheet(c, &format!("player/{look}_act"), 1, at, false),
            _ => {
                let (sheet, mirrored) = self.sided(&format!("player/{look}"), facing_right);
                self.blit_sheet(c, &sheet, frame % 6, at, mirrored)
            }
        };
        if drawn {
            return true;
        }
        let name = if facing_right {
            "spr_pc_sorcer_d"
        } else {
            "spr_pc_sorcer_a"
        };
        self.blit(c, name, frame % 6, Self::cell_rect(at))
    }

    /// The looter as kitted out: the bare figure of their background and,
    /// over it, the sheets of what they wear and hold (`player/armour_*`,
    /// `helm_*`, `held_*`, `off_*`), frame for frame. False if the bare
    /// figure is missing; the fallen pose is the plain one. `sheets` is
    /// the bare figure first, then what goes over it in order.
    pub fn player_dressed(
        &self,
        c: &mut Gd<CanvasItem>,
        at: Vector2,
        facing_right: bool,
        frame: u32,
        sheets: &[&str],
        pose: Pose,
    ) -> bool {
        let draw = |c: &mut Gd<CanvasItem>, sheet: &str| match pose {
            Pose::Strike => {
                self.blit_sheet(c, &format!("player/{sheet}_act"), 0, at, !facing_right)
            }
            _ => {
                let (sheet, mirrored) = self.sided(&format!("player/{sheet}"), facing_right);
                self.blit_sheet(c, &sheet, frame % 6, at, mirrored)
            }
        };
        let Some((figure, layers)) = sheets.split_first() else {
            return false;
        };
        if matches!(pose, Pose::Fallen) || !draw(c, figure) {
            return false;
        }
        let look = figure.strip_suffix("_bare").unwrap_or(figure);
        for layer in layers {
            // The new armour and helms are cut to each looter.
            let own = format!("{look}_{layer}");
            if !look.starts_with(MADE) && self.new_sheet(&format!("player/{own}_d")).is_some() {
                draw(c, &own);
            } else {
                draw(c, layer);
            }
        }
        true
    }

    /// The field's idle strip, also used to preview the chosen looter.
    pub fn player_preview(&self, look: &str) -> Option<Gd<Texture2D>> {
        self.sheet(&format!("player/{look}_d"))
    }

    /// The portrait of a background, for the creation screen.
    pub fn portrait(&self, c: &mut Gd<CanvasItem>, look: &str, dest: Rect2) -> bool {
        if look.starts_with(MADE) {
            return self.face(c, look, dest);
        }
        let Some(texture) = self.sheet(&format!("player/{look}_portrait")) else {
            return false;
        };
        c.draw_texture_rect(&texture, dest, false);
        true
    }
}

/// Every kind of thing in the game is drawn from a picture in
/// `godot/art`, not by the shapes of `paint.rs`: part 14h of the handout.
#[cfg(test)]
mod every_kind_has_a_picture {
    use super::slug;
    use dungeon_core::entity::{GemKind, ItemKind};
    use dungeon_core::ActorKind;
    use std::path::{Path, PathBuf};

    fn art() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../godot/art")
    }

    fn has(path: &str) -> bool {
        art().join(format!("{path}.png")).exists()
    }

    /// Every whole sheet path written in the drawing code, such as
    /// `"structures/urn"`: those built with `format!` are left to the
    /// kind lists below.
    fn named_sheets(source: &str) -> Vec<String> {
        const FOLDERS: [&str; 12] = [
            "portraits/",
            "magic/",
            "ui/",
            "structures/",
            "obstacles/",
            "creatures/",
            "surface/",
            "camp/",
            "tiles/",
            "items/",
            "endings/",
            "chambers/",
        ];
        let mut out = Vec::new();
        for (i, _) in source.match_indices('"') {
            let rest = &source[i + 1..];
            if !FOLDERS.iter().any(|f| rest.starts_with(f)) {
                continue;
            }
            let end = rest.find('"').unwrap_or(0);
            let path = &rest[..end];
            if path.contains('{') || path.ends_with('/') {
                continue;
            }
            out.push(path.to_string());
        }
        out.sort();
        out.dedup();
        out
    }

    #[test]
    fn every_sheet_the_drawing_code_names_is_there() {
        let mut missing = Vec::new();
        let mut named = 0;
        for source in [
            include_str!("art.rs"),
            include_str!("crypt.rs"),
            include_str!("game.rs"),
            include_str!("magic.rs"),
            include_str!("mist.rs"),
            include_str!("../../dungeon_core/src/puzzle.rs"),
        ] {
            for path in named_sheets(source) {
                named += 1;
                if !has(&path) {
                    missing.push(path);
                }
            }
        }
        for &(name, _) in super::SPRITES {
            if !has(name) {
                missing.push(name.to_string());
            }
        }
        assert!(named > 40, "only {named} sheets found: the scan is broken");
        assert!(missing.is_empty(), "no picture for {missing:?}");
    }

    /// Width and height out of a PNG's header.
    fn size(path: &str) -> Option<(u32, u32)> {
        let bytes = std::fs::read(art().join(format!("{path}.png"))).ok()?;
        let at = |i: usize| Some(u32::from_be_bytes(bytes.get(i..i + 4)?.try_into().ok()?));
        Some((at(16)?, at(20)?))
    }

    #[test]
    fn camp_timber_and_cart_have_six_full_size_frames_and_the_old_props_stay_intact() {
        assert_eq!(size("heroic/timber"), Some((6 * 64, 64)));
        assert_eq!(size("heroic/cart"), Some((400, 6 * 120)));
        assert_eq!(size("camp/props"), Some((12 * 32, 32)));
    }

    #[test]
    fn camp_traders_have_pixel_portraits_in_both_styles() {
        use dungeon_core::Trader;
        for trader in Trader::ALL {
            // The patron has story portraits. The other two live in the village.
            if matches!(trader, Trader::Patron | Trader::Farrier | Trader::Alewife) {
                continue;
            }
            let face = format!("portraits/{}", trader.person().id);
            assert_eq!(size(&face), Some((48, 48)), "{face}");
            assert_eq!(size(&format!("heroic/{face}")), Some((48, 48)), "{face}");
        }
    }

    #[test]
    fn country_and_story_speakers_keep_both_portrait_sizes() {
        let check = |name: &str| {
            let face = format!("portraits/{name}");
            assert_eq!(size(&face), Some((96, 96)), "{face}");
            assert_eq!(size(&format!("heroic/{face}")), Some((48, 48)), "{face}");
        };
        for home in dungeon_core::homes::Home::ALL {
            check(&format!("home_{}", crate::homes::sheet_of(home)));
        }
        for name in [
            "farrier",
            "alewife",
            "hob",
            "jenet",
            "corm",
            "sele",
            "tam",
            "nan",
            "odrun",
            "vergevil",
            "chamberlain",
        ] {
            check(name);
        }
    }

    #[test]
    fn riding_keeps_the_whole_item_in_either_hand() {
        for layer in ["held_longbow", "off_shield", "off_lamp", "held_lamp_unlit"] {
            assert_eq!(super::seated_height(layer), 1.);
        }
        for layer in ["wanderer_bare", "~looter", "armour_mail", "helm_cap"] {
            assert_eq!(super::seated_height(layer), 40. / 64.);
        }
    }

    #[test]
    fn both_hands_show_whether_a_lamp_burns() {
        use dungeon_core::ItemKind::{GraveLamp, OilLamp};
        for kind in [OilLamp, GraveLamp] {
            for (lit, expected) in [(true, "lamp"), (false, "lamp_unlit")] {
                assert_eq!(crate::game::held_sheet(kind, lit), Some(expected));
                let mut item = super::Item::blank(kind);
                item.lit = lit;
                let name = slug(kind.name());
                let picture = super::item_slug(&item);
                assert_eq!(picture, if lit { name } else { format!("{name}_unlit") });
                assert_eq!(size(&format!("items/{picture}")), Some((64, 32)));
                assert_eq!(size(&format!("items/{picture}_inv")), Some((16, 16)));
                for hand in ["held", "off"] {
                    let name = format!("player/{hand}_{expected}");
                    assert_eq!(size(&format!("{name}_a")), Some((384, 64)));
                    for style in ["", "heroic/"] {
                        assert_eq!(size(&format!("{style}{name}_d")), Some((384, 64)));
                        assert_eq!(size(&format!("{style}{name}_act")), Some((128, 64)));
                    }
                }
            }
        }
    }

    /// What is held has the frames it had in the old style. The figures that
    /// hold it are laid together (`figure.rs`).
    #[test]
    fn everything_that_is_held_is_there_in_the_new_style() {
        let mut names: Vec<String> = Vec::new();
        for file in std::fs::read_dir(art().join("player")).expect("no folder") {
            let file = file.expect("unreadable").file_name();
            let Some(name) = file.to_str().and_then(|f| f.strip_suffix(".png")) else {
                continue;
            };
            // The game mirrors what looks right instead of keeping both.
            let held = name.starts_with("held_") || name.starts_with("off_");
            if held && !name.ends_with("_a") {
                names.push(format!("player/{name}"));
            }
        }
        assert!(names.len() > 60, "only {} sheets found", names.len());
        names.retain(|n| size(n).is_none() || size(&format!("heroic/{n}")) != size(n));
        assert!(names.is_empty(), "missing or of another size: {names:?}");
    }

    /// The people and creatures in the new style have the frames of the old.
    #[test]
    fn every_new_creature_stands_in_for_an_old_one() {
        let mut found = 0;
        for file in std::fs::read_dir(art().join("heroic/creatures")).expect("no folder") {
            let file = file.expect("unreadable").file_name();
            let Some(name) = file.to_str().and_then(|f| f.strip_suffix(".png")) else {
                continue;
            };
            found += 1;
            assert_eq!(
                size(&format!("heroic/creatures/{name}")),
                size(&format!("creatures/{name}")),
                "{name}"
            );
        }
        assert!(found >= 61, "only {found} drawn");
    }

    #[test]
    fn compact_kit_covers_long_weapons_in_sheet_order() {
        let (_, kinds) = include_str!("../../../tools/art/pack_gear.py")
            .split_once("KINDS = (")
            .unwrap();
        let names: Vec<_> = kinds
            .split_once(')')
            .unwrap()
            .0
            .split(',')
            .map(|s| s.trim().trim_matches('\''))
            .filter(|s| !s.is_empty())
            .collect();
        let mut mapped = vec![None; names.len()];
        for &kind in ItemKind::ALL {
            let frame = super::kit_frame(kind);
            let (w, h) = kind.grid_size();
            let main = dungeon_core::EquipSlot::MainHand;
            if h >= 2 * w && kind.equip_slots().contains(&main) {
                assert!(frame.is_some(), "no compact icon for {kind:?}");
            }
            if let Some(i) = frame {
                assert_eq!(names[i as usize], slug(kind.name()));
                assert!(mapped[i as usize].replace(kind).is_none());
            }
        }
        assert!(mapped.iter().all(Option::is_some));
        assert_eq!(size("ui/kit"), Some((names.len() as u32 * 32, 128)));
    }

    #[test]
    fn every_item_and_gem_has_a_picture() {
        // The four of the old set have pictures of their own names.
        let old = [
            ItemKind::Sword,
            ItemKind::Torch,
            ItemKind::ChainmailCoat,
            ItemKind::Bag,
        ];
        let mut missing: Vec<String> = ItemKind::ALL
            .iter()
            .filter(|k| !old.contains(k))
            .map(|k| format!("items/{}", slug(k.name())))
            .filter(|p| !has(p))
            .collect();
        missing.extend(
            GemKind::ALL
                .iter()
                .map(|g| format!("items/{}", slug(g.name())))
                .filter(|p| !has(p)),
        );
        assert!(missing.is_empty(), "no picture for {missing:?}");
    }

    #[test]
    fn beer_has_distinct_inventory_and_ground_pictures_until_drained() {
        let mut mug = super::Item::blank(ItemKind::WoodenMug);
        let full = super::item_slug(&mug);
        mug.fuel = 0;
        let empty = super::item_slug(&mug);
        let skin = super::item_slug(&super::Item::blank(ItemKind::BeerSkin));
        assert_ne!(full, empty);
        assert_ne!(
            skin,
            super::item_slug(&super::Item::blank(ItemKind::Waterskin))
        );
        for name in [full, empty, skin] {
            for ending in ["", "_inv"] {
                let path = format!("items/{name}{ending}");
                assert!(has(&path), "no picture for {path}");
            }
        }
    }

    #[test]
    fn school_books_and_scrolls_have_both_inventory_and_floor_art() {
        for kind in [
            ItemKind::ArcaneSpellbook,
            ItemKind::BloodSpellbook,
            ItemKind::NecromancySpellbook,
            ItemKind::SpellScroll,
        ] {
            let name = super::item_slug(&super::Item::blank(kind));
            for ending in ["", "_inv"] {
                let path = format!("items/{name}{ending}");
                assert!(has(&path), "no picture for {path}");
            }
        }
    }

    #[test]
    fn everything_in_the_two_rooms_below_has_a_picture() {
        use dungeon_core::below::Dweller;
        use dungeon_core::gate::Fallen;
        for who in [
            Dweller::Elder,
            Dweller::Lighter,
            Dweller::Child,
            Dweller::Pallet,
            Dweller::Lamp,
            Dweller::Table,
            Dweller::Board,
            Dweller::Skulls,
            Dweller::King,
            Dweller::Courtier,
        ] {
            assert!(has(super::dweller_sheet(who)), "no picture for {who:?}");
        }
        for who in [Fallen::Rider, Fallen::Sergeant] {
            assert!(has(super::fallen_sheet(who)), "no picture for {who:?}");
        }
        for who in dungeon_core::jobs::Sought::ALL {
            assert!(has(super::sought_sheet(who)), "no picture for {who:?}");
        }
        assert!(has("creatures/chamberlain") && has("creatures/odrun"));
        for face in [
            "hollow_elder",
            "hollow_boy",
            "ghoul_king",
            "chamberlain",
            "odrun",
        ] {
            assert!(has(&format!("portraits/{face}")));
        }
    }

    #[test]
    fn the_princess_can_lose_her_chains_without_waking() {
        let mut wyrm = dungeon_core::wyrm::WyrmState::default();
        for (free, awake, sheet) in [
            (false, false, "princess"),
            (true, false, "princess_sleeping"),
            (true, true, "princess_free"),
        ] {
            wyrm.chains_off = free;
            wyrm.awake = awake;
            assert_eq!(super::princess_look(&wyrm), sheet);
            assert!(has(&format!("creatures/{sheet}")));
        }
    }

    #[test]
    fn every_creature_and_person_has_a_picture() {
        let data = dungeon_core::data::GameData::embedded().expect("the data");
        // Looters are drawn from the player's sheets, by background.
        let mut kinds: Vec<ActorKind> = data
            .creatures
            .iter()
            .map(|c| c.id)
            .filter(|k| !matches!(k, ActorKind::Looter | ActorKind::RisenLooter))
            .collect();
        kinds.extend([
            ActorKind::Torchbearer,
            ActorKind::Porter,
            ActorKind::Digger,
            ActorKind::LoreReader,
            ActorKind::ManAtArms,
            ActorKind::Princess,
            ActorKind::BloodSorceress,
            ActorKind::Sealkeeper,
            ActorKind::KingsRider,
        ]);
        let missing: Vec<String> = kinds
            .iter()
            .map(|k| format!("creatures/{}", slug(k.name())))
            .filter(|p| !has(p))
            .collect();
        assert!(missing.is_empty(), "no picture for {missing:?}");
        let looks = dungeon_core::Background::ALL
            .iter()
            .map(|b| super::background_slug(*b))
            .chain(["wanderer".to_string()]);
        for look in looks {
            for end in ["a", "d", "act", "bare_a", "bare_d", "bare_act", "portrait"] {
                let sheet = format!("player/{look}_{end}");
                assert!(has(&sheet), "no picture for {sheet}");
            }
        }
    }

    #[test]
    fn every_animal_of_the_woods_has_five_frames() {
        use dungeon_core::wildlife::Carcass;
        for what in Carcass::ALL {
            let path = format!(
                "{}/../../godot/art/{}.png",
                env!("CARGO_MANIFEST_DIR"),
                super::carcass_sheet(what)
            );
            let head = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let size = |at: usize| u32::from_be_bytes(head[at..at + 4].try_into().unwrap());
            assert_eq!(size(16), 5 * size(20), "{path}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dungeon_core::Cover;

    /// Rock goes up in storeys, one at a time, and a lone crag has one.
    #[test]
    fn a_mass_of_rock_rises_toward_its_middle() {
        let mut level = dungeon_core::Level::new(40, 40);
        for (x, y) in (0..1600).map(|n| (n % 40, n / 40)) {
            let rock = (8..32).contains(&x) && (8..32).contains(&y) || (x, y) == (3, 3);
            level.set_tile(
                x,
                y,
                if rock {
                    Tile::Crag { variant: 0 }
                } else {
                    Tile::Grass { variant: 0 }
                },
            );
        }
        assert_eq!(storeys(&level, 5, 5), 0);
        assert_eq!(storeys(&level, 3, 3), 1);
        assert_eq!(storeys(&level, 20, 20), 3);
        for (x, y) in (0..1521).map(|n| (n % 39, n / 39)) {
            let here = storeys(&level, x, y);
            for next in [storeys(&level, x + 1, y), storeys(&level, x, y + 1)] {
                assert!((here - next).abs() <= 1, "at {x},{y}: {here} and {next}");
            }
        }
    }

    #[test]
    fn one_kind_of_ground_gives_way_to_another_in_a_corner() {
        let mut level = dungeon_core::Level::new(6, 6);
        for y in 0..6 {
            for x in 0..6 {
                level.set_tile(x, y, Tile::Grass { variant: 0 });
            }
        }
        // Heather to the north and the west of (2, 2).
        for (x, y) in [(1, 1), (2, 1), (1, 2)] {
            level.set_tile(x, y, Cover::Heather.over(0));
        }
        let heather = Cover::Heather as i32 * 4;
        assert_eq!(ground_corners(&level, 2, 2), [heather + 3]);
        assert!(
            ground_corners(&level, 1, 1).is_empty(),
            "nothing on heather"
        );
        assert!(ground_corners(&level, 3, 3).is_empty());
        // One bare tile in the middle of heather is heather too.
        for (x, y) in [(3, 2), (2, 3)] {
            level.set_tile(x, y, Cover::Heather.over(0));
        }
        assert_eq!(ground_layers(&level, 2, 2), [(Cover::Heather as i32, 15)]);
        // Not over a road, nor both ways where two kinds meet.
        level.set_tile(2, 2, Tile::Path);
        assert!(ground_corners(&level, 2, 2).is_empty());
        level.set_tile(2, 2, Cover::Bracken.over(0));
        assert!(ground_corners(&level, 2, 2).is_empty());
        // The old road fills up where it is broad.
        let mut road = dungeon_core::Level::new(4, 4);
        for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            road.set_tile(x, y, Tile::Path);
        }
        assert_eq!(ground_corners(&road, 0, 0), [(PLOUGH + 1) * 4 + 1]);
        road.set_tile(1, 1, Tile::Grass { variant: 0 });
        assert!(ground_corners(&road, 0, 0).is_empty());
        assert_eq!(ground_corners(&road, 1, 1), [(PLOUGH + 1) * 4 + 7]);
        // Deep water rounds off as the shallows do.
        for (x, y, deep) in [(1, 1, true), (2, 1, false), (1, 2, true)] {
            level.set_tile(x, y, Tile::Water { deep });
        }
        assert_eq!(ground_corners(&level, 2, 2), [(BOG + 1) * 4 + 3]);
    }
}
