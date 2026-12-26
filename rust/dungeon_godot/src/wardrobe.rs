//! Colours of cloth, skin and hair. The sheets are drawn in ramps of eight
//! inks (`RAMPS` in tools/art/sculpt.py), and a colour is one ramp put in
//! the place of another.

use dungeon_core::clothes::Dye;
use godot::classes::{Image, ImageTexture, Texture2D};
use godot::prelude::*;

pub type Ramp = [u32; 8];

/// Undyed cloth, which the pictures for the pack are drawn in.
pub const WOOL: Ramp = [
    0x150e0b, 0x2a1c14, 0x45301f, 0x634730, 0x846142, 0xa68059, 0xc8a57b, 0xe6cca6,
];
const RED: Ramp = [
    0x16060c, 0x330912, 0x580f1a, 0x821823, 0xad2a2a, 0xd24a33, 0xec7a4a, 0xffb478,
];
const MOSS: Ramp = [
    0x0a0f0c, 0x141d13, 0x23301c, 0x364827, 0x4f6335, 0x718349, 0x9da769, 0xcfcf98,
];
const BLUE: Ramp = [
    0x0a0c18, 0x141a30, 0x202c4e, 0x30457a, 0x47659c, 0x6b8dba, 0x9dbad6, 0xd8e6f0,
];
const VIOLET: Ramp = [
    0x10071a, 0x220e2c, 0x391843, 0x57265c, 0x7a3a76, 0xa0568c, 0xc47e9e, 0xe6b2b8,
];
const UMBER: Ramp = [
    0x140809, 0x26110f, 0x40201a, 0x5e3324, 0x804a30, 0xa56a44, 0xca9264, 0xeec493,
];
const BLACK: Ramp = [
    0x09070c, 0x110d15, 0x1c1722, 0x2b2431, 0x3f3745, 0x5a5160, 0x7b7380, 0xa8a0a6,
];
const STEEL: Ramp = [
    0x0f0f17, 0x20212e, 0x363a4c, 0x555c70, 0x7c8496, 0xa7aeb8, 0xd2d6d6, 0xfbf8ec,
];

pub fn cloth(dye: Dye) -> &'static Ramp {
    match dye {
        Dye::Undyed => &WOOL,
        Dye::Red => &RED,
        Dye::Green => &MOSS,
        Dye::Blue => &BLUE,
        Dye::Violet => &VIOLET,
        Dye::Brown => &UMBER,
        Dye::Black => &BLACK,
        Dye::Grey => &STEEL,
    }
}

/// The picture in other colours: each ink of the first ramp of a pair turned
/// into that of the second.
pub fn recoloured(texture: &Gd<Texture2D>, swaps: &[(&Ramp, &Ramp)]) -> Option<Gd<Texture2D>> {
    let mut image = texture.get_image()?;
    if image.is_compressed() {
        image.decompress();
    }
    image.convert(godot::classes::image::Format::RGBA8);
    let mut data = image.get_data();
    swap_inks(data.as_mut_slice(), swaps);
    let (w, h) = (image.get_width(), image.get_height());
    let out = Image::create_from_data(w, h, false, godot::classes::image::Format::RGBA8, &data)?;
    ImageTexture::create_from_image(&out).map(|t| t.upcast())
}

/// The same on the bytes of a picture, four to a pixel.
pub fn swap_inks(pixels: &mut [u8], swaps: &[(&Ramp, &Ramp)]) {
    for px in pixels.chunks_exact_mut(4) {
        let ink = u32::from_be_bytes([0, px[0], px[1], px[2]]);
        let new = swaps.iter().find_map(|(from, to)| {
            let i = from.iter().position(|c| *c == ink)?;
            Some(to[i])
        });
        if let Some(new) = new {
            px[..3].copy_from_slice(&new.to_be_bytes()[1..]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ramps are written down twice: here and where the art is made.
    #[test]
    fn the_ramps_are_those_of_the_art() {
        let source = include_str!("../../../tools/art/sculpt.py");
        for (name, ramp) in [
            ("wool", WOOL),
            ("red", RED),
            ("moss", MOSS),
            ("blue", BLUE),
            ("violet", VIOLET),
            ("umber", UMBER),
            ("black", BLACK),
            ("steel", STEEL),
        ] {
            let inks: Vec<String> = ramp.iter().map(|c| format!("{c:06x}")).collect();
            let row = format!("\"{name}\": \"{}\"", inks.join(" "));
            assert!(source.contains(&row), "{row}");
        }
    }

    #[test]
    fn a_colour_is_swapped_ink_for_ink() {
        let mut px = [0x15, 0x0e, 0x0b, 255, 1, 2, 3, 4];
        swap_inks(&mut px, &[(&WOOL, &RED)]);
        assert_eq!(px, [0x16, 0x06, 0x0c, 255, 1, 2, 3, 4]);
    }
}
