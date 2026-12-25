//! The looter's map of the level they are on: what has been seen, the
//! names of districts walked, chalk marks, notes and what the diggers
//! said, from the whole field down to a district. A place on it can be
//! walked to on one order.

use godot::classes::image::Format;
use godot::classes::{
    CanvasItem, Control, IControl, Image, ImageTexture, InputEvent, InputEventMouseButton,
    InputEventMouseMotion, Texture2D,
};
use godot::global::MouseButton;
use godot::prelude::*;

use crate::game::Game;

use crate::front::{dialog, FAINT, GOLD, INK, PANEL};
const CHALK: Color = Color::from_rgba(0.95, 0.95, 0.92, 1.0);
const RUMOUR: Color = Color::from_rgba(0.72, 0.52, 0.86, 1.0);
const LEAD: Color = Color::from_rgba(0.93, 0.25, 0.2, 1.0);
const WAY: Color = Color::from_rgba(0.95, 0.8, 0.4, 0.85);

/// Screen pixels to a tile at each step of zoom: the whole field, then
/// closer, down to one district filling the screen.
pub(crate) const STEPS: [f32; 4] = [3.0, 6.0, 12.0, 24.0];
const TOP: f32 = 54.0;
const BOTTOM: f32 = 52.0;

/// What a pin on the map stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PinKind {
    Burglar,
    Chalk,
    Note,
    Rumour,
    /// A place somebody in camp has sent the looter to.
    Lead,
    /// What stands on the ground of a hexagon: the stones or the tower.
    Place,
    /// A mound's mouth, by how it was found: open, shut, robbed, fallen.
    Mound(u8),
    Down,
    Up,
    Shaft,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pin {
    pub cell: (i32, i32),
    pub kind: PinKind,
    pub text: String,
}

/// A horizontal strip of remembered terrain, cut at a change of light
/// or the edge of exploration. Built once on opening the travel map.
#[derive(Debug, Clone)]
pub(crate) struct TerrainStrip {
    texture: Gd<Texture2D>,
    tiles: Rect2,
    source: Rect2,
    tint: Color,
    /// The same picture at half the size, for the map seen whole: at less
    /// than its own size a picture loses every other tree.
    far: Option<Gd<Texture2D>>,
    /// Drawn no smaller than this many pixels, so that a plant is still
    /// found on the map of a whole hexagon.
    least: f32,
}

impl TerrainStrip {
    /// What grows and lies between the mounds, as one picture over the
    /// moor: four pixels a tile, from the sheet the field is drawn with.
    fn ground(world: &dungeon_core::World, art: &crate::art::Art) -> Option<Self> {
        const SIDE: usize = 4;
        let mut sheet = art.sheet("surface/ground")?.get_image()?;
        if sheet.is_compressed() {
            sheet.decompress();
        }
        sheet.convert(godot::classes::image::Format::RGBA8);
        // Each pixel is the mean of the eight by eight it stands for.
        for _ in 0..3 {
            sheet.shrink_x2();
        }
        let across = sheet.get_width() as usize;
        let from = sheet.get_data();
        let from = from.as_slice();
        let level = world.current_level();
        let (w, h) = (level.width as usize, level.height as usize);
        let land = world.hexagon().is_some();
        let mut px = vec![0u8; w * h * SIDE * SIDE * 4];
        for y in 0..level.height {
            for x in 0..level.width {
                if !level.is_remembered(x, y) {
                    continue;
                }
                // The open country is known whole, and is one picture.
                let at = dungeon_core::GridPos::new(0, x, y);
                let lit = land || world.is_visible(at);
                let shade = if lit {
                    [1., 1., 1.]
                } else {
                    [0.64, 0.68, 0.76]
                };
                // The paving is too fine to see at this size, so the worn
                // earth under it is drawn whole.
                if level.tile(x, y) == dungeon_core::Tile::Path {
                    for i in 0..SIDE * SIDE {
                        let (dx, dy) = (i % SIDE, i / SIDE);
                        let to = ((y as usize * SIDE + dy) * w * SIDE + x as usize * SIDE + dx) * 4;
                        for (k, tone) in [158., 138., 100.].into_iter().enumerate() {
                            px[to + k] = (tone * shade[k]) as u8;
                        }
                        px[to + 3] = 255;
                    }
                    continue;
                }
                for layer in crate::art::ground_layers(level, x, y) {
                    let (u, v) = crate::art::ground_source(layer, x, y);
                    for i in 0..SIDE * SIDE {
                        let (dx, dy) = (i % SIDE, i / SIDE);
                        let source =
                            ((v as usize * SIDE + dy) * across + u as usize * SIDE + dx) * 4;
                        let to = ((y as usize * SIDE + dy) * w * SIDE + x as usize * SIDE + dx) * 4;
                        let (over, was) =
                            (from[source + 3] as f32 / 255., px[to + 3] as f32 / 255.);
                        let alpha = over + was * (1. - over);
                        if alpha <= 0. {
                            continue;
                        }
                        for k in 0..3 {
                            let new = from[source + k] as f32 * shade[k] * over;
                            let old = px[to + k] as f32 * was * (1. - over);
                            px[to + k] = ((new + old) / alpha) as u8;
                        }
                        px[to + 3] = (alpha * 255.) as u8;
                    }
                }
                let sown = land
                    .then(|| crate::hud_ui::sown_colour(world, at))
                    .flatten();
                if let Some(tone) = sown {
                    for i in 0..SIDE * SIDE {
                        let (dx, dy) = (i % SIDE, i / SIDE);
                        let to = ((y as usize * SIDE + dy) * w * SIDE + x as usize * SIDE + dx) * 4;
                        // Rows, or a path with ragged sides.
                        let part = if (dx + dy * 3 + x as usize).is_multiple_of(4) {
                            0.45
                        } else {
                            0.8
                        };
                        let was = px[to + 3] as f32 / 255.;
                        let alpha = part + was * (1. - part);
                        for (k, t) in tone.into_iter().enumerate() {
                            let old = px[to + k] as f32 * was * (1. - part);
                            px[to + k] = ((t as f32 * part + old) / alpha) as u8;
                        }
                        px[to + 3] = (alpha * 255.) as u8;
                    }
                }
            }
        }
        if land {
            Self::growth(world, art, &mut px, SIDE);
        }
        let size = Vector2::new((w * SIDE) as f32, (h * SIDE) as f32);
        let mut image = Image::create_from_data(
            size.x as i32,
            size.y as i32,
            false,
            godot::classes::image::Format::RGBA8,
            &PackedByteArray::from(px),
        )?;
        let texture = ImageTexture::create_from_image(&image)?.upcast();
        let far = land
            .then(|| {
                image.shrink_x2();
                ImageTexture::create_from_image(&image)
            })
            .flatten();
        Some(Self {
            far: far.map(|t| t.upcast()),
            least: 0.,
            texture,
            tiles: Rect2::new(Vector2::ZERO, Vector2::new(w as f32, h as f32)),
            source: Rect2::new(Vector2::ZERO, size),
            tint: Color::WHITE,
        })
    }

    /// Lays the trees and the rock of the open country over the picture of
    /// its ground, and a shade over what lies past its edge.
    fn growth(world: &dungeon_core::World, art: &crate::art::Art, px: &mut [u8], side: usize) {
        let level = world.current_level();
        let across = level.width as usize * side;
        let sheet = art.sheet("surface/growth").and_then(|t| t.get_image());
        if let Some(mut sheet) = sheet {
            if sheet.is_compressed() {
                sheet.decompress();
            }
            sheet.convert(godot::classes::image::Format::RGBA8);
            for _ in 0..3 {
                sheet.shrink_x2();
            }
            let from = sheet.get_data();
            let from = from.as_slice();
            let row = sheet.get_width() as usize;
            let small = crate::paint::TILE / side as f32;
            for y in 0..level.height {
                for x in 0..level.width {
                    let Some(frame) = crate::art::growth_frame(level.tile(x, y)) else {
                        continue;
                    };
                    let tree = matches!(level.tile(x, y), dungeon_core::Tile::Tree { .. });
                    let tone = if tree { 0.58 } else { 1. };
                    let corner = crate::art::growth_corner(Vector2i::new(x, y)) / small;
                    let (u, v) = (frame.position / small).to_tuple();
                    let (fw, fh) = (frame.size / small).to_tuple();
                    for dy in 0..fh as i32 {
                        for dx in 0..fw as i32 {
                            let (tx, ty) = (corner.x as i32 + dx, corner.y as i32 + dy);
                            if tx < 0 || ty < 0 || tx >= across as i32 {
                                continue;
                            }
                            let source =
                                ((v as usize + dy as usize) * row + u as usize + dx as usize) * 4;
                            let to = (ty as usize * across + tx as usize) * 4;
                            // Shrunk so far the leaves are half air. They are
                            // set thicker and darker, or a wood would not
                            // read as one.
                            let over = (from[source + 3] as f32 / 90.).min(1.);
                            let was = px[to + 3] as f32 / 255.;
                            let alpha = over + was * (1. - over);
                            if over <= 0. {
                                continue;
                            }
                            for k in 0..3 {
                                let new = from[source + k] as f32 * tone * over;
                                let old = px[to + k] as f32 * was * (1. - over);
                                px[to + k] = ((new + old) / alpha) as u8;
                            }
                            px[to + 3] = (alpha * 255.) as u8;
                        }
                    }
                }
            }
        }
        for (n, p) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (n % across / side, n / across / side);
            if world.past_the_edge(dungeon_core::GridPos::new(0, x as i32, y as i32)) {
                // Half of the dark of the page comes through.
                let was = p[3] as f32 / 255.;
                let alpha = 0.62 + was * 0.38;
                for (k, dark) in [14., 16., 15.].into_iter().enumerate() {
                    p[k] = ((dark * 0.62 + p[k] as f32 * was * 0.38) / alpha) as u8;
                }
                p[3] = (alpha * 255.) as u8;
            }
        }
    }

    pub fn moor(world: &dungeon_core::World, art: &crate::art::Art) -> Vec<Self> {
        use dungeon_core::{GridPos, Tile};
        let mut strips = Vec::new();
        let level = world.current_level();
        if world.player().pos.level != 0 || world.at_camp() {
            return strips;
        }
        let bounds = Rect2i::new(Vector2i::ZERO, Vector2i::new(level.width, level.height));
        let wild = world.in_the_wild().is_some();
        let sample = |strips: &mut Vec<Self>,
                      area: Rect2i,
                      texture: &Gd<Texture2D>,
                      source: Rect2,
                      tint: Color,
                      hill: bool| {
            let step = source.size / area.size.to_vector2();
            let Some(clipped) = area.intersect(bounds) else {
                return;
            };
            for y in clipped.position.y..clipped.end().y {
                let light = |x| {
                    let tile = level.tile(x, y);
                    if level.is_remembered(x, y)
                        && (matches!(tile, Tile::Mound(_))
                            || (!hill
                                && (matches!(
                                    tile,
                                    Tile::Grass { .. }
                                        | Tile::Bog { .. }
                                        | Tile::Water { .. }
                                        | Tile::Tree { .. }
                                        | Tile::Boards { .. }
                                        | Tile::Crag { .. }
                                ) || world.on_old_road(GridPos::new(0, x, y)))))
                    {
                        let at = GridPos::new(0, x, y);
                        Some(world.is_visible(at) || world.hexagon().is_some())
                    } else {
                        None
                    }
                };
                let mut x = clipped.position.x;
                while x < clipped.end().x {
                    let first = x;
                    let lit = light(x);
                    x += 1;
                    while x < clipped.end().x && light(x) == lit {
                        x += 1;
                    }
                    let Some(lit) = lit else { continue };
                    let pos = Vector2i::new(first, y);
                    let size = Vector2::new((x - first) as f32, 1.);
                    let offset = (pos - area.position).to_vector2() * step;
                    strips.push(Self {
                        far: None,
                        least: 0.,
                        texture: texture.clone(),
                        tiles: Rect2::new(pos.to_vector2(), size),
                        source: Rect2::new(source.position + offset, size * step),
                        tint: if lit {
                            tint
                        } else {
                            tint * Color::from_rgb(0.64, 0.68, 0.76)
                        },
                    });
                }
            }
        };
        if let Some(grass) = art.sheet("surface/moor") {
            let source = Rect2::new(Vector2::ZERO, grass.get_size());
            let side = crate::paint::TILE as i32;
            let patch = Vector2i::new(grass.get_width() / side, grass.get_height() / side);
            for y in (0..level.height).step_by(patch.y as usize) {
                for x in (0..level.width).step_by(patch.x as usize) {
                    if wild {
                        let tiles = Rect2i::new(Vector2i::new(x, y), patch)
                            .intersect(bounds)
                            .expect("it begins inside");
                        let step = source.size / patch.to_vector2();
                        strips.push(Self {
                            far: None,
                            least: 0.,
                            texture: grass.clone(),
                            tiles: Rect2::new(tiles.position.to_vector2(), tiles.size.to_vector2()),
                            source: Rect2::new(source.position, tiles.size.to_vector2() * step),
                            tint: Color::from_rgb(0.9, 1., 0.92),
                        });
                        continue;
                    }
                    sample(
                        &mut strips,
                        Rect2i::new(Vector2i::new(x, y), patch),
                        &grass,
                        source,
                        Color::from_rgb(0.9, 1., 0.92),
                        false,
                    );
                }
            }
        }
        if let (Some(area), Some(texture)) =
            (crate::art::crown_area(world), art.sheet("surface/crown"))
        {
            sample(
                &mut strips,
                area,
                &texture,
                Rect2::new(Vector2::ZERO, texture.get_size()),
                Color::WHITE,
                false,
            );
        }
        strips.extend(Self::ground(world, art));
        for hill in crate::art::Barrow::in_chunk(world, bounds) {
            if let Some((texture, source, tint)) = hill.painting(art) {
                sample(&mut strips, hill.rect, &texture, source, tint, true);
            }
        }
        // Paving and stones are just terrain. They do not consume cursor
        // stops, reveal unexplored cells or obscure the route and notes.
        use dungeon_core::bushcraft::Raised;
        use dungeon_core::{Scenery, StructureKind};
        let paving = art.sheet("surface/old_road");
        let stones = art.sheet("surface/landmarks");
        let herbs = art.sheet("surface/herbs");
        let camps = art.sheet("surface/features");
        let roofs = art.sheet("surface/raised");
        let snares = art.sheet("surface/snare");
        let traps = art.sheet("surface/withy");
        let spots = art.sheet("surface/spots");
        for y in 0..level.height {
            for x in 0..level.width {
                if !level.is_remembered(x, y) {
                    continue;
                }
                let p = GridPos::new(0, x, y);
                let (texture, frame) = if !wild && world.on_old_road(p) {
                    (&paving, crate::art::old_road_frame(world, p) as i32)
                } else {
                    let Some(found) = level.cell(x, y).and_then(|cell| {
                        cell.structures.iter().find_map(|&id| {
                            let s = world.structure(id);
                            if s.hidden || s.gone {
                                return None;
                            }
                            match s.kind {
                                StructureKind::Scenery(Scenery::StandingStone) => {
                                    Some((&stones, 4))
                                }
                                StructureKind::Scenery(Scenery::CarvedStone) => Some((&stones, 5)),
                                StructureKind::Scenery(Scenery::Herb(plant)) => {
                                    Some((&herbs, plant as i32))
                                }
                                StructureKind::Raised(Raised::Fire) => {
                                    Some((&camps, if world.fire_burns(id) { 12 } else { 14 }))
                                }
                                StructureKind::Raised(Raised::LeanTo) => Some((&roofs, 0)),
                                StructureKind::Spot(spot) => Some((&spots, spot as i32)),
                                StructureKind::Raised(Raised::Withy) => {
                                    Some((&traps, i32::from(world.fish_in(id) > 0)))
                                }
                                StructureKind::Raised(Raised::Snare) => Some((
                                    &snares,
                                    i32::from(s.state != dungeon_core::OpenState::Open),
                                )),
                                _ => None,
                            }
                        })
                    }) else {
                        continue;
                    };
                    found
                };
                let least = if std::ptr::eq(texture, &herbs) {
                    12.
                } else if std::ptr::eq(texture, &camps)
                    || std::ptr::eq(texture, &roofs)
                    || std::ptr::eq(texture, &snares)
                    || std::ptr::eq(texture, &traps)
                {
                    18.
                } else if std::ptr::eq(texture, &spots) {
                    26.
                } else {
                    0.
                };
                let from = texture;
                if let Some(texture) = texture {
                    // The foot of a tall frame is what stands on the tile.
                    let (side, foot) = if std::ptr::eq(from, &spots) {
                        (crate::art::SPOT.x, crate::art::SPOT.y - crate::art::SPOT.x)
                    } else {
                        (texture.get_height() as f32, 0.)
                    };
                    strips.push(Self {
                        far: None,
                        least,
                        texture: texture.clone(),
                        tiles: Rect2::new(Vector2::new(x as f32, y as f32), Vector2::ONE),
                        source: Rect2::new(
                            Vector2::new(side * frame as f32, foot),
                            Vector2::splat(side),
                        ),
                        tint: if world.is_visible(p) {
                            Color::WHITE
                        } else {
                            Color::from_rgb(0.75, 0.78, 0.85)
                        },
                    });
                }
            }
        }
        strips.extend(
            crate::landmarks::on_the_map(world, art).map(|(texture, tiles, source)| Self {
                least: 0.,
                far: None,
                texture,
                tiles,
                source,
                tint: Color::WHITE,
            }),
        );
        strips.extend(crate::homes::on_the_map(world, art).into_iter().map(
            |(texture, tiles, source)| Self {
                least: 0.,
                far: None,
                texture,
                tiles,
                source,
                tint: Color::WHITE,
            },
        ));
        if world.village_ground() {
            strips.extend(
                crate::village::on_the_map(art).map(|(texture, tiles, source)| Self {
                    least: 0.,
                    far: None,
                    texture,
                    tiles,
                    source,
                    tint: Color::WHITE,
                }),
            );
        }
        strips
    }
}

/// Everything the map shows, as the game hands it over.
#[derive(Debug, Clone, Default)]
pub(crate) struct MapData {
    pub width: i32,
    pub height: i32,
    /// The first and last column and row the looter remembers, below
    /// ground: `(x0, y0, x1, y1)`.
    pub known: Option<(i32, i32, i32, i32)>,
    pub camp: bool,
    /// The name of the village, on its own ground.
    pub village: Option<String>,
    /// One RGBA pixel a tile, in row order; nothing where unseen.
    pub pixels: Vec<u8>,
    pub terrain: Vec<TerrainStrip>,
    pub title: String,
    pub looter: (i32, i32),
    /// District centres, or the sites and outdoor stalls in camp.
    pub names: Vec<((f32, f32), String)>,
    pub pins: Vec<Pin>,
}

#[derive(GodotClass)]
#[class(base=Control)]
pub struct MapUi {
    base: Base<Control>,
    pub(crate) game: Option<Gd<Game>>,
    data: MapData,
    texture: Option<Gd<ImageTexture>>,
    step: usize,
    /// The tile at the middle of the screen.
    centre: Vector2,
    pub(crate) cursor: (i32, i32),
    /// The way the looter would walk to the cursor, if one is known.
    pub(crate) route: Vec<(i32, i32)>,
    /// A note being written.
    pub(crate) typing: Option<String>,
    blink: f64,
}

#[godot_api]
impl IControl for MapUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            game: None,
            data: MapData::default(),
            texture: None,
            step: 0,
            centre: Vector2::ZERO,
            cursor: (0, 0),
            route: Vec::new(),
            typing: None,
            blink: 0.0,
        }
    }

    fn process(&mut self, delta: f64) {
        if self.base().is_visible() {
            self.blink += delta;
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let mut c = self.to_gd().upcast::<CanvasItem>();
        let size = self.base().get_size();
        let font = self.base().get_theme_default_font();
        let text = |c: &mut Gd<CanvasItem>, at: Vector2, s: &str, px: i32, col: Color| {
            if let Some(font) = &font {
                // A dark edge keeps words readable over the ground.
                c.draw_string_ex(font, at + Vector2::new(1.0, 1.0), s)
                    .font_size(px + 4)
                    .modulate(Color::from_rgba(0.0, 0.0, 0.0, 0.85))
                    .done();
                c.draw_string_ex(font, at, s)
                    .font_size(px + 4)
                    .modulate(col)
                    .done();
            }
        };
        let width = |s: &str, px: i32| {
            font.as_ref()
                .map_or(0.0, |f| f.get_string_size_ex(s).font_size(px + 4).done().x)
        };
        c.draw_rect(Rect2::new(Vector2::ZERO, size), PANEL);

        let scale = self.scale_for(size);
        let origin = self.origin(size);
        if let Some(texture) = &self.texture {
            let all = Rect2::new(
                origin,
                Vector2::new(self.data.width as f32, self.data.height as f32) * scale,
            );
            c.draw_texture_rect(texture, all, false);
            c.draw_rect_ex(all, FAINT).filled(false).width(1.0).done();
        }
        let spot = |cell: (i32, i32)| {
            origin + Vector2::new(cell.0 as f32 + 0.5, cell.1 as f32 + 0.5) * scale
        };

        // The same painting at every scale keeps the outer cairns and the
        // common hill recognisable. Route and entrance pins stay on top.
        if !self.data.terrain.is_empty() {
            let view = Rect2::new(Vector2::ZERO, size);
            for strip in &self.data.terrain {
                let dest = Rect2::new(
                    origin + strip.tiles.position * scale,
                    strip.tiles.size * scale,
                );
                let dest = dest.grow(((strip.least - dest.size.x) / 2.).max(0.));
                if view.intersects(dest) {
                    let (texture, source) = match &strip.far {
                        Some(half) if scale < 3. => {
                            let source =
                                Rect2::new(strip.source.position / 2., strip.source.size / 2.);
                            (half, source)
                        }
                        _ => (&strip.texture, strip.source),
                    };
                    c.draw_texture_rect_region_ex(texture, dest, source)
                        .modulate(strip.tint)
                        .done();
                }
            }
        }

        // The way to the cursor, a dot a step.
        let dot = (scale / 3.0).max(1.0);
        for cell in &self.route {
            let at = spot(*cell);
            c.draw_rect(
                Rect2::new(at - Vector2::splat(dot / 2.0), Vector2::splat(dot)),
                WAY,
            );
        }

        let centre = |at: (f32, f32)| origin + Vector2::new(at.0, at.1) * scale;
        if let Some(name) = self.data.village.as_ref().filter(|_| self.step == 0) {
            // From this far off the houses have no room for their own.
            let middle = Vector2::splat(self.data.names.len().max(1) as f32);
            let sum =
                |of: fn(&(f32, f32)) -> f32| self.data.names.iter().map(|n| of(&n.0)).sum::<f32>();
            let at = centre((sum(|p| p.0) / middle.x, sum(|p| p.1) / middle.y));
            let at = at - Vector2::new(width(name, 17) / 2., 34. * scale);
            text(&mut c, at, name, 17, GOLD);
        } else if self.data.camp || self.data.village.is_some() {
            // Reserve every marker before fitting the signs around them.
            let px = if self.step <= 1 { 12 } else { 15 };
            let mut occupied = vec![Rect2::new(spot(self.data.looter), Vector2::ZERO).grow(9.)];
            for (at, _) in &self.data.names {
                let marker = Rect2::new(centre(*at), Vector2::ZERO);
                occupied.push(marker.grow(4.));
                c.draw_rect(marker.grow(3.), PANEL);
                c.draw_rect(marker.grow(2.), GOLD);
            }
            // Give the two close-set stalls first choice on the market road.
            for (at, name) in self.data.names.iter().rev() {
                let pin = centre(*at);
                let size = Vector2::new(width(name, px) + 10., px as f32 + 6.);
                let area = (0..5)
                    .flat_map(|row| {
                        let gap = 6. + row as f32 * (size.y + 2.);
                        [-gap - size.y, gap].into_iter().flat_map(move |dy| {
                            [0., -0.2, 0.2, -0.4, 0.4, -0.6, 0.6].map(|dx| {
                                Rect2::new(pin + Vector2::new((dx - 0.5) * size.x, dy), size)
                            })
                        })
                    })
                    .find(|r| occupied.iter().all(|other| !other.intersects(*r)))
                    .unwrap_or(Rect2::new(
                        pin - Vector2::new(size.x / 2., size.y + 6.),
                        size,
                    ));
                occupied.push(area.grow(2.));
                let end = pin.clamp(area.position, area.end());
                c.draw_line(pin, end, GOLD);
                c.draw_rect(area, Color::from_rgba(0.04, 0.04, 0.03, 0.83));
                text(
                    &mut c,
                    area.position + Vector2::new(5., px as f32 + 2.),
                    name,
                    px,
                    FAINT,
                );
            }
        } else {
            for (at, name) in &self.data.names {
                let px = if self.step == 0 { 13 } else { 17 };
                // Above the middle, where the pins are thickest.
                let at = centre(*at) - Vector2::new(width(name, px) / 2., scale * 6.);
                text(&mut c, at, name, px, FAINT);
            }
        }

        let r = (scale * 0.8).clamp(4.0, 9.0);
        for pin in &self.data.pins {
            let at = spot(pin.cell);
            match pin.kind {
                PinKind::Burglar => {
                    // A hood and shoulders, only while the person is in sight.
                    let green = Color::from_rgba8(112, 224, 182, 255);
                    c.draw_circle(at, r + 1., Color::from_rgba8(12, 26, 32, 255));
                    c.draw_circle(at - Vector2::new(0., r * 0.36), r * 0.38, green);
                    c.draw_line_ex(
                        at + Vector2::new(-r * 0.55, r * 0.42),
                        at + Vector2::new(r * 0.55, r * 0.42),
                        green,
                    )
                    .width((r * 0.43).max(1.))
                    .done();
                }
                PinKind::Chalk => {
                    let d = Vector2::new(r * 0.7, r * 0.7);
                    let e = Vector2::new(r * 0.7, -r * 0.7);
                    c.draw_line_ex(at - d, at + d, CHALK).width(2.0).done();
                    c.draw_line_ex(at - e, at + e, CHALK).width(2.0).done();
                }
                PinKind::Note => {
                    c.draw_line_ex(at, at - Vector2::new(0.0, r * 1.6), GOLD)
                        .width(2.0)
                        .done();
                    c.draw_rect(
                        Rect2::new(at - Vector2::new(0.0, r * 1.6), Vector2::new(r, r * 0.8)),
                        GOLD,
                    );
                }
                PinKind::Rumour => {
                    let points = PackedVector2Array::from(&[
                        at - Vector2::new(0.0, r * 1.5),
                        at + Vector2::new(r, 0.0) - Vector2::new(0.0, r * 0.2),
                        at + Vector2::new(0.0, r * 1.1),
                        at - Vector2::new(r, 0.0) - Vector2::new(0.0, r * 0.2),
                    ]);
                    c.draw_colored_polygon(&points, RUMOUR);
                }
                PinKind::Lead => {
                    // A red ring round the mound's own mark.
                    for (wide, col) in [(5.0, PANEL), (2.5, LEAD)] {
                        c.draw_arc_ex(at, r * 1.9, 0.0, std::f32::consts::TAU, 32, col)
                            .width(wide)
                            .done();
                    }
                }
                PinKind::Place => {
                    for (out, col) in [(3.0, PANEL), (1.0, GOLD), (-2.0, PANEL)] {
                        let r = r * 1.2 + out;
                        let points = PackedVector2Array::from(&[
                            at - Vector2::new(0.0, r),
                            at + Vector2::new(r, 0.0),
                            at + Vector2::new(0.0, r),
                            at - Vector2::new(r, 0.0),
                        ]);
                        c.draw_colored_polygon(&points, col);
                    }
                }
                PinKind::Mound(look) => {
                    // A lintel with an open passage, a blocking slab, a
                    // broken post or a cross. Readable without colour.
                    let stone = match look {
                        0 => Color::from_rgba8(167, 224, 144, 255),
                        1 => Color::from_rgba8(240, 218, 172, 255),
                        2 => Color::from_rgba8(204, 167, 127, 255),
                        _ => Color::from_rgba8(242, 119, 86, 255),
                    };
                    let r = r.round();
                    let block =
                        |x, y, w, h| Rect2::new(at + Vector2::new(x, y), Vector2::new(w, h));
                    let post = (r * 0.45).round();
                    c.draw_rect(block(-r - 1., -r, 2. * r + 2., 2. * r + 1.), PANEL);
                    if look == 3 {
                        for side in [-1., 1.] {
                            let d = Vector2::new(r, r * side) * 0.8;
                            c.draw_line_ex(at - d, at + d, stone).width(2.).done();
                        }
                    } else {
                        c.draw_rect(block(-r, 1. - r, 2. * r, post), stone);
                        c.draw_rect(block(-r, 1. - r, post, 2. * r - 1.), stone);
                        let top = if look == 2 { r * 0.4 } else { 1. - r };
                        c.draw_rect(block(r - post, top, post, r - top), stone);
                        if look == 1 {
                            c.draw_rect(
                                block(
                                    -r + post + 1.,
                                    post + 2. - r,
                                    2. * (r - post - 1.),
                                    2. * r - post - 2.,
                                ),
                                stone,
                            );
                        }
                    }
                }
                PinKind::Down | PinKind::Up | PinKind::Shaft => {
                    let up = pin.kind == PinKind::Up;
                    let tip = if up { -r } else { r };
                    let points = PackedVector2Array::from(&[
                        at + Vector2::new(-r * 0.8, -tip * 0.6),
                        at + Vector2::new(r * 0.8, -tip * 0.6),
                        at + Vector2::new(0.0, tip),
                    ]);
                    let col = if pin.kind == PinKind::Shaft {
                        Color::from_rgba(0.5, 0.7, 0.9, 1.0)
                    } else {
                        GOLD
                    };
                    c.draw_colored_polygon(&points, col);
                }
            }
            // Words show close in, or under the cursor.
            let near = pin.cell == self.cursor;
            if !pin.text.is_empty()
                && pin.kind != PinKind::Rumour
                && !matches!(pin.kind, PinKind::Mound(_) | PinKind::Burglar)
                && (self.step >= 2 || near || pin.kind == PinKind::Place)
            {
                // Clear of a lead's ring.
                let out = match pin.kind {
                    PinKind::Lead => r * 2.2 + 5.0,
                    PinKind::Place => r * 1.2 + 4.0,
                    _ => r,
                };
                text(
                    &mut c,
                    at + Vector2::new(out + 3.0, 4.0),
                    &pin.text,
                    13,
                    if pin.kind == PinKind::Chalk {
                        CHALK
                    } else {
                        GOLD
                    },
                );
            }
        }

        // The looter, beating so it is found at a glance.
        let beat = ((self.blink * 3.0).sin() * 0.5 + 0.5) as f32;
        let here = spot(self.data.looter);
        c.draw_circle(
            here,
            (scale * 0.5).max(3.0) + beat * 2.0,
            Color::from_rgba(1.0, 0.35, 0.2, 0.35),
        );
        c.draw_circle(
            here,
            (scale * 0.35).max(2.0),
            Color::from_rgba(1.0, 0.92, 0.75, 1.0),
        );

        // The cursor: a box round its tile and hairs out from it.
        let at = spot(self.cursor);
        let half = (scale / 2.0).max(3.0) + 1.0;
        c.draw_rect_ex(
            Rect2::new(at - Vector2::splat(half), Vector2::splat(half * 2.0)),
            GOLD,
        )
        .filled(false)
        .width(1.0)
        .done();
        for d in [
            Vector2::new(1.0, 0.0),
            Vector2::new(-1.0, 0.0),
            Vector2::new(0.0, 1.0),
            Vector2::new(0.0, -1.0),
        ] {
            c.draw_line(at + d * (half + 2.0), at + d * (half + 8.0), GOLD);
        }

        // Head and foot.
        let frame = dialog(&self.base());
        c.draw_style_box(&frame, Rect2::new(Vector2::ZERO, Vector2::new(size.x, TOP)));
        c.draw_style_box(
            &frame,
            Rect2::new(
                Vector2::new(0.0, size.y - BOTTOM),
                Vector2::new(size.x, BOTTOM),
            ),
        );
        text(&mut c, Vector2::new(26.0, 34.0), &self.data.title, 20, GOLD);
        let what = self.under_cursor();
        let w = width(&what, 15);
        text(
            &mut c,
            Vector2::new(size.x - 26.0 - w, 33.0),
            &what,
            15,
            INK,
        );
        let foot = match &self.typing {
            Some(words) => {
                let bar = if (self.blink * 2.0) as i64 % 2 == 0 {
                    "_"
                } else {
                    " "
                };
                format!("Note: {words}{bar}    Enter: write it   Esc: leave it")
            }
            None => "Arrows: move (Shift: far)   + / -: zoom   Enter: walk there   N: note   \
                     Delete: strike note   Tab: next mark   Home: yourself   M / Esc: close"
                .to_string(),
        };
        text(
            &mut c,
            Vector2::new(26.0, size.y - 20.0),
            &foot,
            14,
            if self.typing.is_some() { GOLD } else { FAINT },
        );
    }

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if self.typing.is_some() {
            return;
        }
        if let Ok(motion) = event.clone().try_cast::<InputEventMouseMotion>() {
            if let Some(cell) = self.cell_at(motion.get_position()) {
                if cell != self.cursor {
                    self.cursor = cell;
                    self.tell("map_cursor_moved");
                }
            }
        } else if let Ok(button) = event.try_cast::<InputEventMouseButton>() {
            if !button.is_pressed() {
                return;
            }
            match button.get_button_index() {
                MouseButton::LEFT => {
                    if let Some(cell) = self.cell_at(button.get_position()) {
                        self.cursor = cell;
                        self.tell(if button.is_double_click() {
                            "map_walk"
                        } else {
                            "map_cursor_moved"
                        });
                    }
                }
                MouseButton::WHEEL_UP => self.zoom(1),
                MouseButton::WHEEL_DOWN => self.zoom(-1),
                _ => {}
            }
        }
    }
}

/// The scale that shows all of a level. A small one, like the camp, grows
/// to whole pixels short of the next step.
fn whole_scale(room: Vector2, width: i32, height: i32) -> f32 {
    let fit = (room.x / width.max(1) as f32).min(room.y / height.max(1) as f32);
    if fit > STEPS[0] {
        fit.floor().min(STEPS[1] - 1.0)
    } else {
        fit.max(0.1)
    }
}

/// The step at which the ground known so far fills the page, and the
/// middle of it. Nothing where the whole level does as well.
fn known_view(known: (i32, i32, i32, i32), room: Vector2) -> Option<(usize, Vector2)> {
    let (x0, y0, x1, y1) = known;
    // Room for the names round the edge.
    let (w, h) = ((x1 - x0 + 9) as f32, (y1 - y0 + 9) as f32);
    let step = (1..STEPS.len() - 1)
        .rev()
        .find(|s| w * STEPS[*s] <= room.x && h * STEPS[*s] <= room.y)?;
    Some((
        step,
        Vector2::new((x0 + x1 + 1) as f32 / 2.0, (y0 + y1 + 1) as f32 / 2.0),
    ))
}

impl MapUi {
    fn scale_for(&self, size: Vector2) -> f32 {
        if self.step > 0 {
            return STEPS[self.step];
        }
        // Fit the field between the two panels, leaving space for pins.
        let room = size - Vector2::new(16., TOP + BOTTOM + 16.);
        whole_scale(room, self.data.width, self.data.height)
    }

    /// Where on the screen the map's corner lies.
    fn origin(&self, size: Vector2) -> Vector2 {
        let scale = self.scale_for(size);
        let middle = Vector2::new(size.x / 2.0, TOP + (size.y - TOP - BOTTOM) / 2.0);
        (middle - self.centre * scale).round()
    }

    fn cell_at(&self, at: Vector2) -> Option<(i32, i32)> {
        let size = self.base().get_size();
        if at.y < TOP || at.y > size.y - BOTTOM {
            return None;
        }
        let cell = (at - self.origin(size)) / self.scale_for(size);
        let cell = (cell.x.floor() as i32, cell.y.floor() as i32);
        ((0..self.data.width).contains(&cell.0) && (0..self.data.height).contains(&cell.1))
            .then_some(cell)
    }

    /// The game comes back for the cursor once this call is over.
    fn tell(&mut self, what: &str) {
        self.base_mut().queue_redraw();
        if let Some(mut game) = self.game.clone() {
            game.call_deferred(what, &[]);
        }
    }

    /// What the top line says of the tile under the cursor.
    pub(crate) fn under_cursor(&self) -> String {
        let mut parts: Vec<String> = self
            .data
            .pins
            .iter()
            .filter(|p| p.cell == self.cursor && !p.text.is_empty())
            .map(|p| match p.kind {
                PinKind::Chalk => format!("Chalked: {}", p.text),
                PinKind::Note => format!("Note: {}", p.text),
                PinKind::Rumour => format!("They say: {}", p.text),
                _ => p.text.clone(),
            })
            .collect();
        let steps = self.route.len();
        if steps > 0 {
            let unit = if steps == 1 { "step" } else { "steps" };
            parts.push(format!("{steps} {unit}"));
        }
        parts.push(format!("({}, {})", self.cursor.0, self.cursor.1));
        parts.join("   ")
    }

    /// Opens the map on new ground, or brings it up to date.
    pub(crate) fn show(&mut self, data: MapData, fresh: bool) {
        let bytes = PackedByteArray::from(data.pixels.as_slice());
        self.texture =
            Image::create_from_data(data.width, data.height, false, Format::RGBA8, &bytes)
                .and_then(|image| ImageTexture::create_from_image(&image));
        if fresh {
            self.cursor = data.looter;
            self.route.clear();
            self.typing = None;
            self.step = 0;
            self.centre = Vector2::new(data.width as f32 / 2.0, data.height as f32 / 2.0);
            // A small level is looked at close.
            let room = self.base().get_size() - Vector2::new(0.0, TOP + BOTTOM);
            while self.step + 1 < STEPS.len()
                && data.width as f32 * STEPS[self.step + 1] <= room.x
                && data.height as f32 * STEPS[self.step + 1] <= room.y
            {
                self.step += 1;
            }
            // Below ground the rest is only dark: open on what is known.
            if self.step == 0 {
                if let Some((step, middle)) = data.known.and_then(|k| known_view(k, room)) {
                    self.step = step;
                    self.centre = middle;
                }
            }
        }
        self.data = data;
        self.base_mut().queue_redraw();
    }

    pub(crate) fn step(&self) -> usize {
        self.step
    }

    /// Closer or further, about the cursor.
    pub(crate) fn zoom(&mut self, by: i32) {
        let step = (self.step as i32 + by).clamp(0, STEPS.len() as i32 - 1) as usize;
        if step != self.step {
            self.step = step;
            self.follow(true);
        }
    }

    /// Moves the cursor, and the view with it when it nears an edge.
    pub(crate) fn nudge(&mut self, dx: i32, dy: i32) {
        self.cursor = (
            (self.cursor.0 + dx).clamp(0, self.data.width - 1),
            (self.cursor.1 + dy).clamp(0, self.data.height - 1),
        );
        self.follow(false);
    }

    pub(crate) fn go_to(&mut self, cell: (i32, i32)) {
        self.cursor = cell;
        self.follow(true);
    }

    /// The next mark, note or rumour after the cursor, in reading order.
    pub(crate) fn next_mark(&mut self) {
        let mut cells: Vec<(i32, i32)> = self
            .data
            .pins
            .iter()
            .filter(|p| {
                matches!(
                    p.kind,
                    PinKind::Chalk
                        | PinKind::Note
                        | PinKind::Rumour
                        | PinKind::Lead
                        | PinKind::Place
                )
            })
            .map(|p| p.cell)
            .collect();
        cells.sort_by_key(|c| (c.1, c.0));
        cells.dedup();
        let key = (self.cursor.1, self.cursor.0);
        let next = cells
            .iter()
            .find(|c| (c.1, c.0) > key)
            .or(cells.first())
            .copied();
        if let Some(cell) = next {
            self.go_to(cell);
        }
    }

    /// Keeps the cursor on screen; `middle` puts it in the middle.
    fn follow(&mut self, middle: bool) {
        let size = self.base().get_size();
        let scale = self.scale_for(size);
        let room = Vector2::new(size.x, size.y - TOP - BOTTOM) / scale;
        let at = Vector2::new(self.cursor.0 as f32 + 0.5, self.cursor.1 as f32 + 0.5);
        let whole = Vector2::new(self.data.width as f32, self.data.height as f32);
        if middle {
            self.centre = at;
        } else {
            let slack = room / 2.0 - Vector2::splat(3.0);
            self.centre.x = self.centre.x.clamp(at.x - slack.x, at.x + slack.x);
            self.centre.y = self.centre.y.clamp(at.y - slack.y, at.y + slack.y);
        }
        // No further over the edge than it takes to fill the screen.
        for (c, room, whole) in [
            (&mut self.centre.x, room.x, whole.x),
            (&mut self.centre.y, room.y, whole.y),
        ] {
            *c = if whole <= room {
                whole / 2.0
            } else {
                c.clamp(room / 2.0, whole - room / 2.0)
            };
        }
        self.base_mut().queue_redraw();
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;

    #[test]
    fn a_map_opens_on_what_is_known() {
        let room = Vector2::new(1264.0, 600.0);
        // A field of the usual size is shown whole, the camp grows.
        assert!((whole_scale(room, 360, 240) - 2.5).abs() < 0.01);
        assert_eq!(whole_scale(room, 192, 120), 5.0);
        // A few rooms fill the page; most of a level is shown whole.
        let (step, middle) = known_view((10, 20, 40, 40), room).unwrap();
        assert_eq!((step, middle), (2, Vector2::new(25.5, 30.5)));
        assert_eq!(known_view((0, 0, 300, 200), room), None);
    }
}
