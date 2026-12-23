//! The village as it is drawn: the crops, the rails and what stands about
//! go down with the ground, the houses and everybody in them over it.
//! The rules are in `dungeon_core::village`, the pictures come from
//! `tools/art/village_art.py` and `villagers.py`.
use crate::{art::Art, paint::TILE};
use dungeon_core::{
    settlement::{Plot, Site},
    village::{letter, placed, Doing, Fowl, FowlKind, Villager},
    GridPos, World,
};
use godot::{
    classes::{CanvasItem, Texture2D},
    prelude::*,
};

/// What `props.png` holds, in this order.
const PROPS: &str = "bLlWYqveX";
/// The rows of `crops.png`.
const CROPS: &str = "swkot:";
const PROP: Vector2 = Vector2::new(64., 72.);
const CART: Vector2 = Vector2::new(96., 72.);
const RAIL: Vector2 = Vector2::new(32., 48.);
/// The veil over ground that is known and out of sight.
const UNSEEN: f32 = 0.42;
/// How high the front wall of a house comes up under its eave.
const EAVE: f32 = 27.;

type Bounds = (i32, i32, i32, i32);

fn at(x: i32, y: i32) -> Vector2 {
    Vector2::new(x as f32, y as f32) * TILE
}

/// Any number that stays with a tile.
fn roll(x: i32, y: i32) -> u32 {
    ((x * 71 + y * 131 + x * y * 13) as u32).wrapping_mul(2_654_435_761) >> 8
}

/// Where the pictures of a house are, and which pair of them is its own.
pub(crate) fn house(plot: &Plot) -> Option<(&'static str, usize)> {
    Some(match plot.site {
        Site::Barn => ("village/barn", 0),
        Site::Longhouse => ("village/longhouse", 0),
        Site::Croft => ("village/croft", 0),
        Site::Forge => ("village/forge", 0),
        Site::Tavern => ("village/tavern", 0),
        Site::Cottage => ("village/cottage", plot.dye as usize % 3),
        _ => return None,
    })
}

/// How far down its picture the ridge of a house is.
fn ridge(plot: &Plot) -> f32 {
    ((plot.size().1 as f32 * TILE - EAVE + 6.) * 0.36).floor()
}

/// The hearth of a house, or its forge: the tile, and whether it is one.
fn fire(plot: &Plot) -> Option<(i32, i32, bool)> {
    plot.plan().rows.iter().enumerate().find_map(|(y, row)| {
        row.find(['H', 'F'])
            .map(|x| (x as i32, y as i32, row.as_bytes()[x] == b'F'))
    })
}

/// Whether any of the ground round a house is in sight.
fn in_view(world: &World, plot: &Plot) -> bool {
    let (w, h) = plot.size();
    let level = world.player().pos.level;
    (plot.y - 1..=plot.y + h).any(|y| {
        (plot.x - 1..=plot.x + w).any(|x| {
            let edge = y < plot.y || y == plot.y + h || x < plot.x || x == plot.x + w;
            edge && world.is_visible(GridPos::new(level, x, y))
        })
    })
}

fn on_screen(plot: &Plot, (x0, y0, x1, y1): Bounds) -> bool {
    let (w, h) = plot.size();
    // Smoke goes up three tiles over a roof.
    plot.x + w > x0 && plot.x < x1 && plot.y + h > y0 && plot.y - 3 < y1
}

/// The two pictures somebody goes between, and how many beats each is up.
fn poses(does: Doing) -> (u32, u32) {
    match does {
        Doing::Walk => (0, 1),
        Doing::Stand | Doing::Serve | Doing::Sleep => (0, 4),
        Doing::Sit | Doing::Eat | Doing::Drink => (4, 5),
        Doing::Smith | Doing::Scare => (2, 1),
        Doing::Hoe | Doing::Dig | Doing::Draw | Doing::Milk => (2, 2),
        Doing::Pick | Doing::Feed | Doing::Play => (2, 3),
    }
}

impl Art {
    /// One picture of a sheet laid with its lower left on a tile, as much
    /// of it as lies within a part of the canvas.
    #[allow(clippy::too_many_arguments)]
    fn standing(
        &self,
        c: &mut Gd<CanvasItem>,
        path: &str,
        frame: usize,
        size: Vector2,
        corner: Vector2,
        within: Rect2,
        tint: Color,
    ) {
        let Some(sheet) = self.sheet(path) else {
            return;
        };
        let whole = Rect2::new(corner, size);
        let Some(part) = whole.intersect(within) else {
            return;
        };
        let source = Vector2::new(size.x * frame as f32, 0.) + part.position - whole.position;
        c.draw_texture_rect_region_ex(&sheet, part, Rect2::new(source, part.size))
            .modulate(tint)
            .done();
    }

    /// What grows in rows on a tile of the fields.
    pub(crate) fn village_crop(&self, c: &mut Gd<CanvasItem>, x: i32, y: i32) {
        let (Some(row), Some(sheet)) = (CROPS.find(letter(x, y)), self.sheet("village/crops"))
        else {
            return;
        };
        let from = at((roll(x, y) % 4) as i32, row as i32);
        let tile = Vector2::splat(TILE);
        c.draw_texture_rect_region(&sheet, Rect2::new(at(x, y), tile), Rect2::new(from, tile));
    }

    /// A rail, a cart, the well or whatever else stands on a tile of the
    /// village, as much of it as lies within a part of the canvas.
    pub(crate) fn village_prop(
        &self,
        c: &mut Gd<CanvasItem>,
        x: i32,
        y: i32,
        within: Rect2,
        tint: Color,
    ) {
        let here = at(x, y);
        match letter(x, y) {
            '#' => {
                let corner = here - Vector2::new(0., RAIL.y - TILE);
                self.standing(c, "village/fences", rail(x, y), RAIL, corner, within, tint);
            }
            'c' => {
                let corner = here - Vector2::new(16., CART.y - TILE);
                self.standing(c, "village/cart", 0, CART, corner, within, tint);
            }
            ch => {
                if let Some(n) = PROPS.find(ch) {
                    let corner = here - Vector2::new((PROP.x - TILE) / 2., PROP.y - TILE);
                    self.standing(c, "village/props", n, PROP, corner, within, tint);
                }
            }
        }
    }

    /// The houses, each with its roof on or off, and the shade over the
    /// roofs. What goes on in an open one is drawn tile by tile after.
    pub(crate) fn village_houses(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        bounds: Bounds,
    ) {
        let sky = world.ambient_light(world.player().pos.level).min(6);
        for plot in placed().iter().filter(|p| on_screen(p, bounds)) {
            let Some((path, look)) = house(plot) else {
                continue;
            };
            let Some(texture) = self.sheet(path) else {
                continue;
            };
            let (w, h) = plot.size();
            let (origin, size) = (at(plot.x, plot.y), at(w, h));
            let closed = world.roof_closed(plot);
            let frame = 2 * look + usize::from(!closed);
            c.draw_rect(
                Rect2::new(origin + Vector2::new(4., 5.), size),
                Color::from_rgba8(15, 9, 25, 120),
            );
            // The light of the lamps falls tile by tile, which a roof seen
            // whole does not bear. The shader passes over what is tinted.
            let tint = if closed { 0.99 } else { 1. };
            c.draw_texture_rect_region_ex(
                &texture,
                Rect2::new(origin, size),
                Rect2::new(Vector2::new(size.x * frame as f32, 0.), size),
            )
            .modulate(Color::from_rgb(tint, tint, tint))
            .done();
            if closed {
                let mut shade = (6 - sky) as f32 * 0.09;
                if !in_view(world, plot) {
                    shade = shade.max(UNSEEN);
                }
                if shade > 0. {
                    c.draw_rect(
                        Rect2::new(origin, size),
                        Color::from_rgba(0.03, 0.03, 0.07, shade),
                    );
                }
            } else if let Some((x, y, forge)) = fire(plot).filter(|f| !f.2 || at_work(world)) {
                let (path, wide) = if forge {
                    ("village/forge_fire", 2. * TILE)
                } else {
                    ("village/hearth", TILE)
                };
                let size = Vector2::new(wide, TILE);
                let corner = origin + at(x, y);
                let all = Rect2::new(corner, size);
                let frame = (beat % 4) as usize;
                self.standing(c, path, frame, size, corner, all, Color::WHITE);
            }
        }
    }

    /// Everybody who is out of doors or under the roof the looter is
    /// under, with the birds and the dog.
    pub(crate) fn village_folk(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        (x0, y0, x1, y1): Bounds,
    ) {
        let seen = |p: GridPos| {
            (x0..x1).contains(&p.x)
                && (y0..y1).contains(&p.y)
                && world.is_visible(p)
                && !world.covered(p)
        };
        for f in world.village_fowl().into_iter().filter(|f| seen(f.pos)) {
            self.bird(c, &f, beat);
        }
        let mut folk: Vec<Villager> = world
            .villagers()
            .into_iter()
            .filter(|v| seen(v.pos))
            .collect();
        folk.sort_by_key(|v| (v.pos.y, v.pos.x));
        for v in folk {
            let origin = at(v.pos.x, v.pos.y);
            if v.does == Doing::Sleep {
                self.blit_sheet(c, "village/asleep", v.n as u32, origin, false);
                continue;
            }
            let (first, beats) = poses(v.does);
            let frame = first + ((beat + 3 * v.n as u32) / beats) % 2;
            let path = format!("village/{}", v.id);
            self.blit_sheet(c, &path, frame, origin, !v.facing_right);
            let tile = Rect2::new(origin, Vector2::splat(TILE));
            self.village_front(c, v.pos, tile);
        }
    }

    /// What stands in front of somebody hides their legs, and lets the
    /// rest of them through where it is taller than they are.
    pub(crate) fn village_front(&self, c: &mut Gd<CanvasItem>, p: GridPos, tile: Rect2) {
        for y in p.y + 1..=p.y + 2 {
            for x in p.x - 2..=p.x + 1 {
                let ch = letter(x, y);
                if ch == '#' && x == p.x && y == p.y + 1 {
                    self.village_prop(c, x, y, tile, Color::WHITE);
                } else if ch != '#' {
                    self.village_prop(c, x, y, tile, Color::from_rgba(1., 1., 1., 0.6));
                }
            }
        }
    }

    fn bird(&self, c: &mut Gd<CanvasItem>, f: &Fowl, beat: u32) {
        let first = match f.kind {
            FowlKind::Goose => 0,
            FowlKind::Hen => 3,
            FowlKind::Dog => 6,
        };
        let pose = if f.idle { 2 } else { (beat / 2) % 2 };
        self.blit_sheet(
            c,
            "village/fowl",
            first + pose,
            at(f.pos.x, f.pos.y),
            !f.facing_right,
        );
    }

    /// The lamps that are lit, the windows with somebody up behind them,
    /// and the smoke of the hearths.
    pub(crate) fn village_glow(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        bounds: Bounds,
    ) {
        let (x0, y0, x1, y1) = bounds;
        let level = world.player().pos.level;
        let lit = world.village_lamps_lit();
        let glow = self.sheet("camp/glow").filter(|_| lit);
        let flicker = (beat % 3) as f32;
        let shine = |c: &mut Gd<CanvasItem>, middle: Vector2, r: f32| {
            if let Some(glow) = &glow {
                let rect = Rect2::new(middle - Vector2::splat(r), Vector2::splat(2. * r));
                c.draw_texture_rect(glow, rect, false);
            }
        };
        if lit {
            for y in y0..y1 + 2 {
                for x in x0..x1 {
                    let p = GridPos::new(level, x, y);
                    let ch = letter(x, y);
                    if !"Ll".contains(ch) || !world.is_visible(p) || world.covered(p) {
                        continue;
                    }
                    if ch == 'L' {
                        let corner = at(x, y) - Vector2::new((PROP.x - TILE) / 2., PROP.y - TILE);
                        let all = Rect2::new(corner, PROP);
                        self.standing(c, "village/props", 2, PROP, corner, all, Color::WHITE);
                        shine(c, at(x, y) + Vector2::new(16., -18.), 56. + flicker);
                    } else {
                        shine(c, at(x, y) + Vector2::splat(16.), 60. + flicker);
                    }
                }
            }
        }
        let folk = world.villagers();
        let hour =
            world.turn() % (dungeon_core::light::DAY_TURNS + dungeon_core::light::NIGHT_TURNS);
        for plot in placed().iter().filter(|p| on_screen(p, bounds)) {
            if !world.roof_closed(plot) || !in_view(world, plot) {
                continue;
            }
            let up = folk.iter().any(|v| {
                v.does != Doing::Sleep && world.camp_plot(v.pos).is_some_and(|p| p == plot)
            });
            if up && plot.site != Site::Barn {
                let (x, y) = plot.outside();
                shine(c, at(x, y) + Vector2::new(16., -10.), 46. + flicker);
            }
            // A fire is made up in the morning and banked for the night.
            let Some((x, _, forge)) = fire(plot) else {
                continue;
            };
            let burns = if forge {
                at_work(world)
            } else {
                up || hour < 5400
            };
            if burns {
                let middle = x as f32 * TILE + if forge { 32. } else { 16. };
                let top = at(plot.x, plot.y) + Vector2::new(middle, ridge(plot) - 25.);
                let corner = top - Vector2::new(30., 94.);
                let size = Vector2::new(64., 96.);
                let frame = ((beat / 2 + roll(plot.x, plot.y)) % 8) as usize;
                let tint = Color::from_rgba(1., 1., 1., if lit { 0.4 } else { 0.85 });
                let all = Rect2::new(corner, size);
                self.standing(c, "village/smoke", frame, size, corner, all, tint);
            }
        }
    }
}

/// The crops, the rails and the roofs for the map of the ground: each a
/// piece of a picture, with the tiles it covers and where it is taken from.
pub(crate) fn on_the_map(art: &Art) -> impl Iterator<Item = (Gd<Texture2D>, Rect2, Rect2)> {
    let mut all = Vec::new();
    let (crops, rails) = (art.sheet("village/crops"), art.sheet("village/fences"));
    for y in 0..dungeon_core::ground::HEIGHT {
        for x in 0..dungeon_core::ground::WIDTH {
            let ch = letter(x, y);
            let tiles = Rect2::new(at(x, y) / TILE, Vector2::ONE);
            if let (Some(row), Some(crops)) = (CROPS.find(ch), &crops) {
                let source = Rect2::new(at(x % 4, row as i32), Vector2::splat(TILE));
                all.push((crops.clone(), tiles, source));
            } else if let ('#', Some(rails)) = (ch, &rails) {
                let source = Vector2::new(RAIL.x * rail(x, y) as f32, RAIL.y - TILE);
                all.push((
                    rails.clone(),
                    tiles,
                    Rect2::new(source, Vector2::splat(TILE)),
                ));
            }
        }
    }
    for plot in placed() {
        let (w, h) = plot.size();
        let Some((path, look)) = house(plot) else {
            continue;
        };
        if let Some(texture) = art.sheet(path) {
            let size = at(w, h);
            let from = Vector2::new(2. * look as f32 * size.x, 0.);
            let tiles = Rect2::new(at(plot.x, plot.y) / TILE, size / TILE);
            all.push((texture, tiles, Rect2::new(from, size)));
        }
    }
    all.into_iter()
}

/// Which of its neighbours a rail joins, north, east, south and west.
fn rail(x: i32, y: i32) -> usize {
    [(0, -1), (1, 0), (0, 1), (-1, 0)]
        .into_iter()
        .enumerate()
        .filter(|(_, (dx, dy))| letter(x + dx, y + dy) == '#')
        .map(|(n, _)| 1 << n)
        .sum()
}

/// Whether the farrier is at the anvil, and the forge burning for it.
fn at_work(world: &World) -> bool {
    world.villagers().iter().any(|v| v.does == Doing::Smith)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_house_and_everybody_in_the_village_has_a_picture() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/art/");
        for plot in placed() {
            let (path, _) = house(plot).expect("a picture of the house");
            assert!(std::path::Path::new(&format!("{root}{path}.png")).exists());
        }
        for person in dungeon_core::village::ids() {
            let file = format!("{root}village/{person}.png");
            assert!(std::path::Path::new(&file).exists(), "{file}");
        }
    }

    #[test]
    fn whatever_stands_in_the_village_is_drawn() {
        let known = |ch: char| PROPS.contains(ch) || CROPS.contains(ch) || " .,#c+hO~".contains(ch);
        for y in 0..dungeon_core::ground::HEIGHT {
            for x in 0..dungeon_core::ground::WIDTH {
                let housed = placed().iter().any(|p| {
                    let (w, h) = p.size();
                    (p.x..p.x + w).contains(&x) && (p.y..p.y + h).contains(&y)
                });
                assert!(housed || known(letter(x, y)), "{:?}", letter(x, y));
            }
        }
    }
}
