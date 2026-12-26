//! Colours of cloth, skin and hair. The sheets are drawn in ramps of eight
//! inks (`RAMPS` in tools/art/sculpt.py), and a colour is one ramp put in
//! the place of another.

use dungeon_core::clothes::Dye;
use dungeon_core::look::{HairColour, Skin};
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
pub const BLACK: Ramp = [
    0x09070c, 0x110d15, 0x1c1722, 0x2b2431, 0x3f3745, 0x5a5160, 0x7b7380, 0xa8a0a6,
];
pub const STEEL: Ramp = [
    0x0f0f17, 0x20212e, 0x363a4c, 0x555c70, 0x7c8496, 0xa7aeb8, 0xd2d6d6, 0xfbf8ec,
];

/// What the sheets of a figure have in the place of its skin, of its hair and
/// of dyed cloth.
pub const SKIN: Ramp = [
    0x1e0c12, 0x3d181c, 0x662a24, 0x934630, 0xbd6a3c, 0xdd965a, 0xf3c186, 0xffe6b8,
];
const PALE: Ramp = [
    0x22131f, 0x44283a, 0x6f4654, 0x9c6c6c, 0xc4978a, 0xe2bfa6, 0xf6dfc6, 0xfff6e6,
];
const TAN: Ramp = [
    0x190b0f, 0x34151a, 0x552520, 0x7d3c29, 0xa65a35, 0xc98249, 0xe6ae70, 0xfad9a4,
];
const BROWN: Ramp = [
    0x14080a, 0x2a1412, 0x45231b, 0x663827, 0x8a5236, 0xb07449, 0xd49d69, 0xf0ca98,
];
const DARK: Ramp = [
    0x0d0709, 0x1b0f10, 0x2e1a18, 0x472a22, 0x633d2e, 0x83573f, 0x9f7353, 0xbe926c,
];
pub const HAIR: Ramp = [
    0x07060c, 0x0d0c16, 0x161626, 0x24263b, 0x383c57, 0x555c7a, 0x7d86a2, 0xb0bacb,
];
const AUBURN: Ramp = [
    0x150708, 0x2d0d0c, 0x4b1710, 0x712716, 0x9b401f, 0xc4642f, 0xe4934d, 0xfbc684,
];
const COPPER: Ramp = [
    0x1c0806, 0x3d120a, 0x6e210f, 0xa03a16, 0xcb5a22, 0xe8843c, 0xf7b066, 0xffdca0,
];
const BLOND: Ramp = [
    0x24100c, 0x4a2412, 0x7c4518, 0xb0742a, 0xd6a040, 0xefc767, 0xfbe59a, 0xfff9d8,
];
const ASH: Ramp = [
    0x0f0d12, 0x1f1c23, 0x34303a, 0x4d4852, 0x6d6771, 0x8f8990, 0xb4aeb0, 0xd8d3d0,
];
const WHITE: Ramp = [
    0x26232c, 0x47434f, 0x6d6976, 0x95919c, 0xb7b4bb, 0xd3d1d3, 0xeae8e6, 0xfffdf8,
];
pub const DYE: Ramp = [
    0x150a13, 0x310e23, 0x551440, 0x7f1e5c, 0xab2f78, 0xcf5593, 0xea8ab4, 0xfcc6da,
];
/// What things are made of, for the legs of one who sits.
pub const BRONZE: Ramp = [
    0x1f0d0c, 0x432010, 0x704014, 0xa0661e, 0xcb922e, 0xebbd4a, 0xfbe08a, 0xfff8d2,
];
pub const LEATHER: Ramp = [
    0x120a0c, 0x241113, 0x3d1f18, 0x5b3221, 0x7e4a2c, 0xa36a3c, 0xc8925a, 0xe6bd85,
];
pub const FUR: Ramp = [
    0x0f0a0d, 0x1f1516, 0x35251f, 0x50392b, 0x6f523a, 0x937150, 0xb8966e, 0xdcc09a,
];
pub const BONE: Ramp = [
    0x18110f, 0x33271f, 0x57452f, 0x806944, 0xaa8f5e, 0xcdb585, 0xe8d7ac, 0xfbf4d8,
];
pub const IRON: Ramp = [
    0x0a0910, 0x14131c, 0x23232f, 0x383a49, 0x555866, 0x787c89, 0xa4a8ae, 0xd8dad6,
];
/// The one ink of the eyes on the sheets.
pub const EYES: u32 = 0x3f8fb0;

pub fn skin(skin: Skin) -> &'static Ramp {
    match skin {
        Skin::Pale => &PALE,
        Skin::Fair => &SKIN,
        Skin::Tan => &TAN,
        Skin::Brown => &BROWN,
        Skin::Dark => &DARK,
    }
}

pub fn hair(colour: HairColour) -> &'static Ramp {
    match colour {
        HairColour::Black => &HAIR,
        HairColour::Brown => &UMBER,
        HairColour::Auburn => &AUBURN,
        HairColour::Red => &COPPER,
        HairColour::Blond => &BLOND,
        HairColour::Grey => &ASH,
        HairColour::White => &WHITE,
    }
}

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

/// The three inks a liquid is drawn in on the pictures of vials and flasks
/// (`tools/art/items_potions.py`), dark to light.
pub const LIQUID: Ramp = [
    0x461e5a, 0x8246a0, 0xc08ce0, 0xc08ce0, 0xc08ce0, 0xc08ce0, 0xc08ce0, 0xc08ce0,
];

/// The same three in the colour of a look.
pub fn liquid((r, g, b): (u8, u8, u8)) -> Ramp {
    let mix = |part: u32, white: u32| {
        [r, g, b].iter().fold(0, |ink, c| {
            let c = u32::from(*c);
            (ink << 8) | ((c * part + (255 - c) * white) / 100)
        })
    };
    let (dark, light) = (mix(55, 0), mix(100, 45));
    let mut ramp = [light; 8];
    ramp[0] = dark;
    ramp[1] = mix(100, 0);
    ramp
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
    for px in pixels.as_chunks_mut::<4>().0 {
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
            ("skin", SKIN),
            ("pale", PALE),
            ("tan", TAN),
            ("brown", BROWN),
            ("dark", DARK),
            ("hair", HAIR),
            ("auburn", AUBURN),
            ("copper", COPPER),
            ("blond", BLOND),
            ("ash", ASH),
            ("white", WHITE),
            ("dye", DYE),
            ("gold", BRONZE),
            ("leather", LEATHER),
            ("fur", FUR),
            ("bone", BONE),
            ("iron", IRON),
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
