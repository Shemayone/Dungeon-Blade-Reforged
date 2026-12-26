//! A looter's figure, laid together from the sheets of a body, a head, hair
//! and all that is worn (`godot/art/heroic/looter`, made by
//! tools/art/looters_build.py), in the colours they picked.
//!
//! A figure goes by a name that says all of that, such as
//! `~man_lean.square.bob.hair.none.scar.pale.blue+robe:red`, and the drawing
//! code uses it as it does the name of a painted looter: `Art::sheet` lays
//! `player/~…_d` together the first time it is asked for. The old art has
//! its painted looters and never sees such a name.

use dungeon_core::background::whole_kit;
use dungeon_core::clothes::Dye;
use dungeon_core::entity::{Item, ItemKind, Material};
use dungeon_core::look::{Body, Eyes, Hair, Look, Mark, Skin};
use dungeon_core::{Background, KitPlace, World};
use godot::classes::image::Format;
use godot::classes::{CanvasItem, Image, ImageTexture, Texture2D};
use godot::prelude::*;

use crate::art::{background_slug, old_art, Art};
use crate::wardrobe::{
    cloth, swap_inks, Ramp, BLACK, BONE, BRONZE, DYE, EYES, FUR, HAIR, IRON, LEATHER, SKIN, STEEL,
};

/// What a name of a figure begins with.
pub(crate) const MADE: char = '~';
const SIDE: usize = 64;
/// Idle frames, then the blow, then the fallen.
const FRAMES: usize = 8;
/// Where the middle of the face is on the sheet.
const FACE: Vector2 = Vector2::new(33., 12.);
/// The part of the sheet that faces are cut from, for the large ones, and
/// how much finer those are.
const BUST: (usize, usize) = (9, 48);
const FINER: usize = 4;

/// A beat of digging: the frame of the figure it is made from, whether it
/// bends over, and where the hand is (`digging` in tools/art/diggers.py).
struct Dig {
    frame: usize,
    leans: bool,
    fist: (usize, usize),
}

/// The spade sunk and lifted, the pick raised and brought down.
const DIGGING: [Dig; 4] = [
    Dig {
        frame: 6,
        leans: true,
        fist: (47, 22),
    },
    Dig {
        frame: 0,
        leans: false,
        fist: (40, 28),
    },
    Dig {
        frame: 6,
        leans: false,
        fist: (44, 18),
    },
    Dig {
        frame: 6,
        leans: true,
        fist: (47, 22),
    },
];

/// A piece that is worn, its colour, and whether it is of bronze where the
/// sheet has it of iron.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    kind: ItemKind,
    dye: Dye,
    bronze: bool,
}

/// The things that show on a figure: where they lie among the others, the
/// lowest first, and the planes they have a sheet for.
fn cut(kind: ItemKind) -> Option<(u8, &'static [&'static str])> {
    use ItemKind::*;
    Some(match kind {
        WoolTrousers | HideKilt | LeatherLegs => (0, &["trunk"]),
        Sandals | LinenBoots | LeatherBoots | FurBoots | NailedBoots => (1, &["trunk"]),
        ChainmailLegs | Greaves | LegPlates => (2, &["trunk"]),
        LinenTunic | WoolTunic | PaddedJack => (3, &["trunk", "arms"]),
        HideVest => (4, &["trunk"]),
        Robe | LeatherCoat | StuddedCoat | ScaleCoat | ChainmailCoat | MailHauberk | Cuirass
        | Breastplate => (4, &["trunk", "arms"]),
        LeatherBracers | Armguards | MailMittens | Gauntlets => (5, &["arms"]),
        Surcoat => (6, &["trunk"]),
        WoolCloak | DarkCloak | FurCloak => (6, &["back", "front"]),
        FeltHat | WoolHood | WolfHood | Skullcap | NasalHelm | HornedHelm | CrestedHelm
        | GreatHelm | LeatherCap | ChainmailCoif | MournersHood | LampbearersHelm
        | CrownOfTheLowDoor => (7, &["head"]),
        _ => return None,
    })
}

/// What a thing on the head leaves of the hair.
fn under_hat(kind: ItemKind, hair: Hair) -> Option<Hair> {
    use ItemKind::*;
    match kind {
        ChainmailCoif | MournersHood | WoolHood | GreatHelm | WolfHood => None,
        CrownOfTheLowDoor => Some(hair),
        _ if matches!(hair, Hair::Curls | Hair::Crest | Hair::Shaggy) => Some(Hair::Cropped),
        _ => Some(hair),
    }
}

fn slug(kind: ItemKind) -> String {
    kind.name().replace(' ', "_").replace('\'', "")
}

/// The name of a figure.
fn name(look: &Look, pieces: &[Piece]) -> String {
    let mut out = format!(
        "{MADE}{}.{}.{}.{}.{}.{}.{}.{}",
        look.body.slug(),
        look.face.slug(),
        look.hair.slug(),
        look.colour.slug(),
        look.beard.slug(),
        look.mark.slug(),
        look.skin.slug(),
        look.eyes.slug(),
    );
    for p in pieces {
        let metal = if p.bronze { "*" } else { "" };
        out += &format!("+{:?}:{}{metal}", p.kind, p.dye.name());
    }
    out
}

/// Reads a name again.
fn read(name: &str) -> Option<(Look, Vec<Piece>)> {
    fn one<T: Copy>(all: &[T], slug: fn(T) -> &'static str, word: &str) -> Option<T> {
        all.iter().copied().find(|t| slug(*t) == word)
    }
    use dungeon_core::look::{Beard, Face, HairColour};
    let mut parts = name.strip_prefix(MADE)?.split('+');
    let mut words = parts.next()?.split('.');
    let mut next = || words.next();
    let look = Look {
        body: one(Body::ALL, Body::slug, next()?)?,
        face: one(Face::ALL, Face::slug, next()?)?,
        hair: one(Hair::ALL, Hair::slug, next()?)?,
        colour: one(HairColour::ALL, HairColour::slug, next()?)?,
        beard: one(Beard::ALL, Beard::slug, next()?)?,
        mark: one(Mark::ALL, Mark::slug, next()?)?,
        skin: one(Skin::ALL, Skin::slug, next()?)?,
        eyes: one(Eyes::ALL, Eyes::slug, next()?)?,
        ..Look::default()
    };
    let pieces = parts
        .filter_map(|p| {
            let (kind, dye) = p.split_once(':')?;
            Some(Piece {
                kind: ItemKind::ALL
                    .iter()
                    .copied()
                    .find(|k| format!("{k:?}") == kind)?,
                dye: Dye::ALL
                    .into_iter()
                    .find(|d| d.name() == dye.trim_end_matches('*'))?,
                bronze: dye.ends_with('*'),
            })
        })
        .collect();
    Some((look, pieces))
}

fn sorted(mut pieces: Vec<Piece>) -> Vec<Piece> {
    pieces.retain(|p| cut(p.kind).is_some());
    pieces.sort_by_key(|p| cut(p.kind).map(|c| c.0));
    pieces
}

fn piece(item: &Item) -> Piece {
    Piece {
        kind: item.kind,
        dye: item.dye().unwrap_or(Dye::Undyed),
        bronze: item.kind.is_metal_armour()
            && item
                .quality
                .is_some_and(|q| matches!(q.material, Material::Bronze | Material::Copper)),
    }
}

/// The looter in hand, with all that they wear. In the old art the painted
/// figure of their background.
pub(crate) fn of_player(world: &World) -> String {
    if old_art() {
        return painted(world.background());
    }
    let worn = world.player().equipment.iter().flatten();
    name(
        &world.look(),
        &sorted(worn.map(|i| piece(world.item(*i))).collect()),
    )
}

/// Somebody in what their background sets out with.
pub(crate) fn in_kit(look: &Look, background: Option<Background>) -> String {
    if old_art() {
        return painted(background);
    }
    let pieces = whole_kit(background)
        .into_iter()
        .filter_map(|(kind, place)| match place {
            KitPlace::Worn(slot) => Some(Piece {
                kind,
                dye: if kind.worn().dyed {
                    look.dye_for(slot)
                } else {
                    Dye::Undyed
                },
                bronze: false,
            }),
            KitPlace::Pack => None,
        })
        .collect();
    name(look, &sorted(pieces))
}

/// Somebody by their name: a looter from before, or one of the many others
/// about the camp.
pub(crate) fn named(world: &World, who: &str, background: Option<Background>) -> String {
    in_kit(&world.look_of(who, background), background)
}

/// A name that may be one of the painted looters' (`mage`), as somebody
/// with a body of their own.
pub(crate) fn person(look: &str, number: u64) -> String {
    let background = Background::ALL
        .into_iter()
        .find(|b| background_slug(*b) == look);
    if background.is_none() && look != "wanderer" {
        return look.to_string();
    }
    in_kit(&Look::stranger(number, background), background)
}

fn painted(background: Option<Background>) -> String {
    background.map_or_else(|| "wanderer".into(), background_slug)
}

pub(crate) fn eyes(eyes: Eyes) -> u32 {
    match eyes {
        Eyes::Blue => EYES,
        Eyes::Green => 0x6a9a48,
        Eyes::Brown => 0x7c4a28,
        Eyes::Grey => 0x9aa2ae,
    }
}

type Swaps = Vec<(&'static Ramp, &'static Ramp)>;

/// One sheet that is laid on, from below up.
struct Layer {
    sheet: String,
    swaps: Swaps,
    /// Hair, whose outline is left out where the head is behind it.
    soft: bool,
    /// The head, which hair is laid against.
    head: bool,
}

fn layers(look: &Look, pieces: &[Piece]) -> Vec<Layer> {
    let layer = |sheet: String, swaps: Swaps| Layer {
        sheet,
        swaps,
        soft: false,
        head: false,
    };
    let skin: Swaps = vec![(&SKIN, crate::wardrobe::skin(look.skin))];
    let hue: Swaps = vec![(&HAIR, crate::wardrobe::hair(look.colour))];
    let garment = |p: &Piece, plane: &str| {
        let mut swaps: Swaps = vec![(&DYE, cloth(p.dye))];
        if p.bronze {
            swaps.extend([(&STEEL, &BRONZE), (&IRON, &BRONZE)] as [(&Ramp, &Ramp); 2]);
        }
        layer(format!("{}_{plane}", slug(p.kind)), swaps)
    };
    let has = |p: &&Piece, plane: &str| cut(p.kind).is_some_and(|c| c.1.contains(&plane));
    let on = |plane: &'static str| pieces.iter().filter(move |p| has(p, plane));

    let hat = on("head").next();
    let hair = hat.map_or(Some(look.hair), |h| under_hat(h.kind, look.hair));
    let mut out: Vec<Layer> = on("back").rev().map(|p| garment(p, "back")).collect();
    if let Some(hair) = hair.filter(|h| matches!(h, Hair::Long | Hair::Mane | Hair::Tail)) {
        out.push(layer(format!("hair_{}_back", hair.slug()), hue.clone()));
    }
    for plane in ["trunk", "arms"] {
        out.push(layer(format!("skin_{plane}"), skin.clone()));
        out.extend(on(plane).map(|p| garment(p, plane)));
    }
    out.extend(on("front").map(|p| garment(p, "front")));
    out.push(Layer {
        head: true,
        ..layer(format!("face_{}", look.face.slug()), skin.clone())
    });
    if look.mark != Mark::None {
        out.push(layer(format!("mark_{}", look.mark.slug()), skin));
    }
    if look.beard != dungeon_core::look::Beard::None {
        out.push(Layer {
            soft: true,
            ..layer(format!("beard_{}", look.beard.slug()), hue.clone())
        });
    }
    if let Some(hair) = hair.filter(|h| *h != Hair::Shaven) {
        out.push(Layer {
            soft: true,
            ..layer(format!("hair_{}", hair.slug()), hue)
        });
    }
    out.extend(hat.map(|p| garment(p, "head")));
    out
}

/// The inks of the thigh and of the shin of one who sits.
fn legs(look: &Look, pieces: &[Piece]) -> (&'static Ramp, &'static Ramp) {
    use ItemKind::*;
    let bare = crate::wardrobe::skin(look.skin);
    let (mut thigh, mut shin) = (bare, bare);
    for p in pieces {
        let steel: &Ramp = if p.bronze { &BRONZE } else { &IRON };
        match p.kind {
            WoolTrousers => thigh = cloth(p.dye),
            HideKilt => thigh = &FUR,
            LeatherLegs => thigh = &LEATHER,
            Robe => thigh = cloth(p.dye),
            ChainmailLegs => thigh = steel,
            LegPlates => (thigh, shin) = (steel, steel),
            Greaves => shin = &BRONZE,
            LinenBoots => shin = &BONE,
            LeatherBoots | Sandals => shin = &LEATHER,
            FurBoots => shin = &FUR,
            NailedBoots => shin = &BLACK,
            _ => {}
        }
    }
    (thigh, shin)
}

/// Pixels, four bytes each, of a sheet or of frames cut from one.
#[derive(Clone)]
pub(crate) struct Sheet {
    wide: usize,
    pixels: Vec<u8>,
}

impl Sheet {
    fn empty(wide: usize, high: usize) -> Self {
        Self {
            wide,
            pixels: vec![0; wide * high * 4],
        }
    }

    fn high(&self) -> usize {
        self.pixels.len() / 4 / self.wide.max(1)
    }

    /// Lays part of another sheet on this one: `size` pixels from `from`,
    /// at `at`. All of it is either solid or clear.
    fn lay(
        &mut self,
        other: &Sheet,
        from: (usize, usize),
        size: (usize, usize),
        at: (usize, usize),
    ) {
        for y in 0..size.1.min(self.high().saturating_sub(at.1)) {
            for x in 0..size.0 {
                let a = 4 * ((from.1 + y) * other.wide + from.0 + x);
                if other.pixels[a + 3] > 127 {
                    let b = 4 * ((at.1 + y) * self.wide + at.0 + x);
                    self.pixels[b..b + 4].copy_from_slice(&other.pixels[a..a + 4]);
                }
            }
        }
    }

    /// The body above the hips goes forward and down, row by row.
    fn leaning(&self) -> Sheet {
        const HIP: usize = 42;
        const DROP: usize = 4;
        let mut out = Sheet::empty(SIDE, SIDE);
        out.lay(self, (0, HIP), (SIDE, SIDE - HIP), (0, HIP));
        for y in 0..=HIP - DROP {
            let shift = ((HIP - y) as f32 * 0.16).round() as usize;
            out.lay(self, (0, y), (SIDE - shift, 1), (shift, y + DROP));
        }
        out
    }

    /// Twice as fine, with the stairs along every edge cut to half steps: a
    /// corner takes the ink of its two outer neighbours where those agree.
    fn finer(&self) -> Sheet {
        let (wide, high) = (self.wide, self.high());
        let px = |x: usize, y: usize| {
            let i = 4 * (y.min(high - 1) * wide + x.min(wide - 1));
            &self.pixels[i..i + 4]
        };
        let mut out = Sheet::empty(2 * wide, 2 * high);
        for y in 0..high {
            for x in 0..wide {
                let (up, down) = (px(x, y.saturating_sub(1)), px(x, y + 1));
                let (left, right) = (px(x.saturating_sub(1), y), px(x + 1, y));
                for (n, (v, h)) in [(up, left), (up, right), (down, left), (down, right)]
                    .into_iter()
                    .enumerate()
                {
                    let ink = if v == h && up != down && left != right {
                        v
                    } else {
                        px(x, y)
                    };
                    let i = 4 * ((2 * y + n / 2) * 2 * wide + 2 * x + n % 2);
                    out.pixels[i..i + 4].copy_from_slice(ink);
                }
            }
        }
        out
    }

    fn texture(&self) -> Option<Gd<Texture2D>> {
        let (w, h) = (self.wide as i32, self.high() as i32);
        let data = PackedByteArray::from(self.pixels.as_slice());
        let image = Image::create_from_data(w, h, false, Format::RGBA8, &data)?;
        ImageTexture::create_from_image(&image).map(|t| t.upcast())
    }
}

/// Lays hair or a beard on a figure: its soft outline only shows where the
/// head is not behind it.
fn lay_soft(under: &mut [u8], over: &[u8], head: &[bool]) {
    for (i, px) in over.as_chunks::<4>().0.iter().enumerate() {
        if px[3] == 255 || (px[3] > 127 && !head[i]) {
            under[4 * i..4 * i + 3].copy_from_slice(&px[..3]);
            under[4 * i + 3] = 255;
        }
    }
}

impl Art {
    /// The sheet of a made figure: `player/~…_d`, `player/~…_act`,
    /// `player/face_~…`, `camp/seated_~…`, `camp/customer_~…`, `camp/digger_~…` or
    /// `creatures/rider_~…`.
    pub(crate) fn made(&self, path: &str) -> Option<Gd<Texture2D>> {
        let (place, rest) = path.split_once(MADE)?;
        let rest = format!("{MADE}{rest}");
        let whole = |n: &str| self.whole_figure(n);
        let sheet = match place {
            "player/" => {
                if let Some(n) = rest.strip_suffix("_act") {
                    let mut out = Sheet::empty(2 * SIDE, SIDE);
                    out.lay(&whole(n)?, (6 * SIDE, 0), (2 * SIDE, SIDE), (0, 0));
                    out
                } else {
                    let mut out = Sheet::empty(6 * SIDE, SIDE);
                    let n = rest.strip_suffix("_d")?;
                    out.lay(&whole(n)?, (0, 0), (6 * SIDE, SIDE), (0, 0));
                    out
                }
            }
            "player/face_" => {
                let (left, side) = BUST;
                let mut out = Sheet::empty(side, side);
                out.lay(&whole(&rest)?, (left, 0), (side, side), (0, 0));
                out.finer().finer()
            }
            "camp/seated_" => {
                let mut legs = self.raw("seat", 0)?;
                self.dress_legs(&mut legs, &rest);
                let (figure, mut out) = (whole(&rest)?, Sheet::empty(2 * SIDE, SIDE));
                for (i, frame) in [0, 3].into_iter().enumerate() {
                    let at = i * SIDE;
                    out.lay(&legs, (0, 0), (SIDE, SIDE), (at, 0));
                    out.lay(&figure, (frame * SIDE, 0), (SIDE, 40), (at, 5));
                    out.lay(&legs, (SIDE, 0), (SIDE, SIDE), (at, 0));
                }
                out
            }
            "camp/customer_" => {
                let (figure, over) = (whole(&rest)?, self.raw("counter", 0)?);
                let mut out = Sheet::empty(6 * SIDE, SIDE);
                for i in 0..6 {
                    if i < 4 {
                        out.lay(
                            &figure,
                            (3 * (i % 2) * SIDE, 0),
                            (SIDE, SIDE),
                            (i * SIDE, 0),
                        );
                    } else {
                        // Only the head shows over the blanket.
                        out.lay(&figure, (20, 0), (24, 20), (i * SIDE + 20, 5));
                    }
                    out.lay(&over, (i * SIDE, 0), (SIDE, SIDE), (i * SIDE, 0));
                }
                out
            }
            "camp/digger_" => {
                let (figure, over) = (whole(&rest)?, self.raw("digging", 0)?);
                let mut out = Sheet::empty(4 * SIDE, SIDE);
                for (i, dig) in DIGGING.iter().enumerate() {
                    let (from, at) = (dig.frame * SIDE, i * SIDE);
                    if dig.leans {
                        let mut body = Sheet::empty(SIDE, SIDE);
                        body.lay(&figure, (from, 0), (SIDE, SIDE), (0, 0));
                        out.lay(&body.leaning(), (0, 0), (SIDE, SIDE), (at, 0));
                    } else {
                        out.lay(&figure, (from, 0), (SIDE, SIDE), (at, 0));
                    }
                    let body = out.clone();
                    out.lay(&over, (at, 0), (SIDE, SIDE), (at, 0));
                    // The hand again, over what it holds.
                    let fist = (at + dig.fist.0, dig.fist.1);
                    out.lay(&body, fist, (8, 8), fist);
                }
                out
            }
            "creatures/rider_" => {
                let mut leg = self.raw("rider", 0)?;
                self.dress_legs(&mut leg, &rest);
                let robed = read(&rest)?.1.iter().any(|p| p.kind == ItemKind::Robe);
                let side = leg.high();
                let mut out = Sheet::empty(side, side);
                let from = if robed { side } else { 0 };
                out.lay(&leg, (from, 0), (side, side), (0, 0));
                out
            }
            _ => return None,
        };
        sheet.texture()
    }

    fn dress_legs(&self, sheet: &mut Sheet, figure: &str) {
        if let Some((look, pieces)) = read(figure) {
            let (thigh, shin) = legs(&look, &pieces);
            swap_inks(&mut sheet.pixels, &[(&DYE, thigh), (&SKIN, shin)]);
        }
    }

    /// All eight frames of a figure in a row.
    fn whole_figure(&self, figure: &str) -> Option<Sheet> {
        if let Some(known) = self.figures.borrow().get(figure) {
            return Some(known.clone());
        }
        let (look, pieces) = read(figure)?;
        let mut out = Sheet::empty(FRAMES * SIDE, SIDE);
        let mut head = vec![false; FRAMES * SIDE * SIDE];
        for layer in layers(&look, &pieces) {
            let Some(mut sheet) = self.raw(&layer.sheet, look.body as usize) else {
                godot_error!("no sheet looter/{}", layer.sheet);
                continue;
            };
            swap_inks(&mut sheet.pixels, &layer.swaps);
            if layer.head {
                let (from, to) = (EYES.to_be_bytes(), eyes(look.eyes).to_be_bytes());
                for (i, px) in sheet.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    head[i] = px[3] > 0;
                    if px[..3] == from[1..] {
                        px[..3].copy_from_slice(&to[1..]);
                    }
                }
            }
            if layer.soft {
                lay_soft(&mut out.pixels, &sheet.pixels, &head);
            } else {
                out.lay(&sheet, (0, 0), (FRAMES * SIDE, SIDE), (0, 0));
            }
        }
        let mut figures = self.figures.borrow_mut();
        // The looter changes clothes more often than there are people about.
        if figures.len() > 120 {
            figures.clear();
        }
        figures.insert(figure.to_string(), out.clone());
        Some(out)
    }

    /// A row of one of the sheets figures are made of: that of the body, or
    /// the only one.
    fn raw(&self, sheet: &str, row: usize) -> Option<Sheet> {
        let path = format!("res://art/heroic/looter/{sheet}.png");
        let known = self.parts.borrow().get(&path).cloned();
        let all = match known {
            Some(all) => all,
            None => {
                let all = self.pixels(&path)?;
                self.parts.borrow_mut().insert(path, all.clone());
                all
            }
        };
        let high = if all.high() > SIDE && all.high() % SIDE == 0 {
            SIDE
        } else {
            all.high()
        };
        let row = if (row + 1) * high <= all.high() {
            row
        } else {
            0
        };
        let bytes = all.wide * high * 4;
        Some(Sheet {
            wide: all.wide,
            pixels: all.pixels[row * bytes..(row + 1) * bytes].to_vec(),
        })
    }

    fn pixels(&self, path: &str) -> Option<Sheet> {
        let mut image = try_load::<Texture2D>(path).ok()?.get_image()?;
        if image.is_compressed() {
            image.decompress();
        }
        image.convert(Format::RGBA8);
        Some(Sheet {
            wide: image.get_width() as usize,
            pixels: image.get_data().to_vec(),
        })
    }

    /// The face of a figure in a square: so many whole pixels to one of the
    /// sheet as fit. A large one is drawn finer.
    pub(crate) fn face(&self, c: &mut Gd<CanvasItem>, figure: &str, dest: Rect2) -> bool {
        let scale = (dest.size.x / 23.).floor().max(1.);
        let size = dest.size / scale;
        let mut part = Rect2::new((FACE - size / 2.).floor().coord_max(Vector2::ZERO), size);
        let large = scale >= FINER as f32;
        let sheet = if large {
            part.position.x -= BUST.0 as f32;
            part = Rect2::new(part.position * FINER as f32, part.size * FINER as f32);
            self.sheet(&format!("player/face_{figure}"))
        } else {
            self.sheet(&format!("player/{figure}_d"))
        };
        let Some(texture) = sheet else {
            return false;
        };
        c.draw_texture_rect_region(&texture, dest, part);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dungeon_core::look::{Beard, Face, HairColour, Part};
    use std::path::Path;

    /// The size of a sheet of the looters, from the head of its file.
    fn size(sheet: &str) -> Option<(u32, u32)> {
        let root = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../godot/art/heroic/looter/"
        );
        let bytes = std::fs::read(Path::new(root).join(format!("{sheet}.png"))).ok()?;
        let at = |i: usize| Some(u32::from_be_bytes(bytes.get(i..i + 4)?.try_into().ok()?));
        Some((at(16)?, at(20)?))
    }

    fn check(look: &Look, pieces: &[Piece]) {
        for layer in layers(look, pieces) {
            let (wide, high) = size(&layer.sheet).unwrap_or_else(|| panic!("no {}", layer.sheet));
            assert_eq!(wide, 512, "{}", layer.sheet);
            assert!(high == 64 || high == 384, "{}", layer.sheet);
        }
    }

    #[test]
    fn everything_that_can_be_picked_or_worn_has_its_sheets() {
        for part in Part::ALL {
            let mut look = Look::default();
            for _ in 0..24 {
                look.turn(part, 1);
                check(&look, &[]);
            }
        }
        let mut worn = 0;
        for kind in ItemKind::ALL.iter().copied() {
            let slots = kind.equip_slots();
            use dungeon_core::EquipSlot::*;
            let shows = [Head, Body, Under, Over, Arms, Legs, Feet];
            if slots.iter().any(|s| shows.contains(s)) {
                assert!(cut(kind).is_some(), "{kind:?} is worn and does not show");
                let piece = Piece {
                    kind,
                    dye: Dye::Red,
                    bronze: false,
                };
                check(&Look::default(), &[piece]);
                worn += 1;
            }
        }
        assert!(worn > 40, "{worn}");
        assert_eq!(size("seat"), Some((128, 64)));
        assert_eq!(size("counter"), Some((384, 64)));
        assert_eq!(size("digging"), Some((256, 64)));
        assert_eq!(size("rider"), Some((192, 96)));
    }

    #[test]
    fn a_name_says_all_of_a_figure() {
        let look = Look {
            face: Face::Hawk,
            colour: HairColour::White,
            beard: Beard::Forked,
            ..Look::default()
        };
        let pieces = [
            Piece {
                kind: ItemKind::WoolCloak,
                dye: Dye::Blue,
                bronze: false,
            },
            Piece {
                kind: ItemKind::NasalHelm,
                dye: Dye::Undyed,
                bronze: true,
            },
        ];
        let said = name(&look, &pieces);
        let (again, worn) = read(&said).unwrap();
        assert_eq!(worn, pieces);
        assert_eq!(name(&again, &worn), said);
        assert!(read("mage").is_none());
    }

    #[test]
    fn a_hood_hides_the_hair_and_a_helm_presses_it_flat() {
        let look = Look {
            hair: Hair::Curls,
            ..Look::default()
        };
        let sheets = |kind| {
            let piece = Piece {
                kind,
                dye: Dye::Undyed,
                bronze: false,
            };
            layers(&look, &[piece])
                .into_iter()
                .map(|l| l.sheet)
                .filter(|s| s.starts_with("hair"))
                .collect::<Vec<_>>()
        };
        assert!(sheets(ItemKind::WoolHood).is_empty());
        assert_eq!(sheets(ItemKind::Skullcap), ["hair_cropped"]);
        assert_eq!(sheets(ItemKind::CrownOfTheLowDoor), ["hair_curls"]);
    }

    #[test]
    fn the_outline_of_hair_is_left_out_over_the_face() {
        let mut under = [9, 9, 9, 255, 0, 0, 0, 0, 9, 9, 9, 255];
        let over = [1, 1, 1, 254, 1, 1, 1, 254, 2, 2, 2, 255];
        lay_soft(&mut under, &over, &[true, false, true]);
        assert_eq!(under, [9, 9, 9, 255, 1, 1, 1, 255, 2, 2, 2, 255]);
    }

    #[test]
    fn a_large_face_has_its_stairs_cut() {
        // A slope of one ink on another, and a lone pixel, which stays.
        let (ink, bare) = ([9, 9, 9, 255], [0, 0, 0, 0]);
        let rows = ["#...", "##..", "###.", "...."];
        let sheet = Sheet {
            wide: 4,
            pixels: rows
                .iter()
                .flat_map(|r| r.chars().flat_map(|c| if c == '#' { ink } else { bare }))
                .collect(),
        };
        let fine = sheet.finer();
        assert_eq!((fine.wide, fine.high()), (8, 8));
        let at = |x: usize, y: usize| fine.pixels[4 * (y * 8 + x) + 3] == 255;
        // The corner in the step is filled on the near side only.
        assert!(at(2, 1) && !at(3, 0));
        assert!(at(0, 0) && at(3, 4) && !at(7, 7));
    }
}
