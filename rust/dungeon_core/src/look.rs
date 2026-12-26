//! How a looter looks: one of six bodies, a head, hair, a beard, a mark,
//! and the colours of all of it. It has no effect on any roll. The figure
//! and the portrait are laid together from it and from what is worn.

use serde::{Deserialize, Serialize};

use crate::background::Background;
use crate::clothes::Dye;
use crate::rng::Rng;
use crate::world::World;

macro_rules! choices {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = ($slug:literal, $label:literal)),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$(Self::$variant),+];

            /// The word its picture is filed under.
            pub fn slug(self) -> &'static str {
                match self { $(Self::$variant => $slug),+ }
            }

            pub fn name(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }
        }
    };
}

choices!(
    /// The six bodies, in the order of the rows of a sheet.
    Body {
        ManLean = ("man_lean", "Lean"),
        ManStrong = ("man_strong", "Strong"),
        ManHeavy = ("man_heavy", "Heavy"),
        WomanLean = ("woman_lean", "Lean"),
        WomanStrong = ("woman_strong", "Strong"),
        WomanHeavy = ("woman_heavy", "Heavy"),
    }
);
choices!(Face {
    Square = ("square", "Square"),
    Gaunt = ("gaunt", "Gaunt"),
    Hawk = ("hawk", "Hawk-nosed"),
    Broad = ("broad", "Broad"),
    Old = ("old", "Old"),
    Soft = ("soft", "Soft"),
    Sharp = ("sharp", "Sharp"),
    Round = ("round", "Round"),
    Stern = ("stern", "Stern"),
    Crone = ("crone", "Old"),
});
choices!(Hair {
    Shaven = ("shaven", "Shaven"),
    Cropped = ("cropped", "Cropped"),
    Shaggy = ("shaggy", "Shaggy"),
    Bob = ("bob", "To the chin"),
    Long = ("long", "Long"),
    Mane = ("mane", "Wild"),
    Braid = ("braid", "One braid"),
    Braids = ("braids", "Two braids"),
    Tail = ("tail", "Tied back"),
    Crest = ("crest", "Crest"),
    Curls = ("curls", "Curls"),
    Ring = ("ring", "Balding"),
});
choices!(HairColour {
    Black = ("hair", "Black"),
    Brown = ("umber", "Brown"),
    Auburn = ("auburn", "Auburn"),
    Red = ("copper", "Red"),
    Blond = ("blond", "Fair"),
    Grey = ("ash", "Grey"),
    White = ("white", "White"),
});
choices!(Beard {
    None = ("none", "None"),
    Stubble = ("stubble", "Stubble"),
    Moustache = ("moustache", "Moustache"),
    Short = ("short", "Short"),
    Full = ("full", "Full"),
    Forked = ("forked", "Forked"),
});
choices!(Mark {
    None = ("none", "None"),
    Scar = ("scar", "Scar"),
    Paint = ("paint", "War paint"),
    Patch = ("patch", "Eye patch"),
    Ink = ("ink", "Tattoo"),
});
choices!(Skin {
    Pale = ("pale", "Pale"),
    Fair = ("skin", "Fair"),
    Tan = ("tan", "Tanned"),
    Brown = ("brown", "Brown"),
    Dark = ("dark", "Dark"),
});
choices!(Eyes {
    Blue = ("blue", "Blue"),
    Green = ("green", "Green"),
    Brown = ("brown", "Brown"),
    Grey = ("grey", "Grey"),
});

impl Body {
    pub fn woman(self) -> bool {
        matches!(self, Self::WomanLean | Self::WomanStrong | Self::WomanHeavy)
    }

    /// The same build on a woman or on a man.
    pub fn of(woman: bool, build: usize) -> Self {
        Self::ALL[build % 3 + if woman { 3 } else { 0 }]
    }

    pub fn build(self) -> usize {
        self as usize % 3
    }
}

impl Face {
    /// The heads there are for a man, or for a woman.
    pub fn choices(woman: bool) -> &'static [Face] {
        let (men, women) = Self::ALL.split_at(5);
        if woman {
            women
        } else {
            men
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Look {
    pub body: Body,
    pub face: Face,
    pub hair: Hair,
    pub colour: HairColour,
    pub beard: Beard,
    pub mark: Mark,
    pub skin: Skin,
    pub eyes: Eyes,
    /// The colour of the clothes they set out in, and of the cloak or hood.
    pub cloth: Dye,
    pub cloak: Dye,
}

impl Default for Look {
    fn default() -> Self {
        Self::of(None)
    }
}

impl Look {
    /// The figure shown first for a background, and the one a looter from
    /// before there was a choice has.
    pub fn of(background: Option<Background>) -> Look {
        use Background as B;
        let (cloth, cloak) = background.map_or((Dye::Brown, Dye::Brown), |b| b.def().cloth);
        let look = |body, face, hair, colour, beard, mark, skin, eyes| Look {
            body,
            face,
            hair,
            colour,
            beard,
            mark,
            skin,
            eyes,
            cloth,
            cloak,
        };
        use Body::*;
        match background {
            Some(B::Thief) => look(
                ManLean,
                Face::Gaunt,
                Hair::Cropped,
                HairColour::Black,
                Beard::Stubble,
                Mark::None,
                Skin::Fair,
                Eyes::Grey,
            ),
            Some(B::Ranger) => look(
                WomanStrong,
                Face::Sharp,
                Hair::Braid,
                HairColour::Auburn,
                Beard::None,
                Mark::None,
                Skin::Fair,
                Eyes::Green,
            ),
            Some(B::Warrior) => look(
                ManStrong,
                Face::Square,
                Hair::Cropped,
                HairColour::Brown,
                Beard::Short,
                Mark::None,
                Skin::Tan,
                Eyes::Brown,
            ),
            Some(B::Knight) => look(
                WomanStrong,
                Face::Stern,
                Hair::Bob,
                HairColour::Blond,
                Beard::None,
                Mark::None,
                Skin::Fair,
                Eyes::Blue,
            ),
            Some(B::Barbarian) => look(
                ManStrong,
                Face::Hawk,
                Hair::Mane,
                HairColour::Black,
                Beard::None,
                Mark::Paint,
                Skin::Fair,
                Eyes::Blue,
            ),
            Some(B::Mage) => look(
                WomanLean,
                Face::Soft,
                Hair::Long,
                HairColour::Red,
                Beard::None,
                Mark::None,
                Skin::Pale,
                Eyes::Green,
            ),
            Some(B::Sorcerer) => look(
                ManHeavy,
                Face::Broad,
                Hair::Shaven,
                HairColour::Black,
                Beard::Forked,
                Mark::Ink,
                Skin::Tan,
                Eyes::Brown,
            ),
            Some(B::Gravedigger) => look(
                ManHeavy,
                Face::Old,
                Hair::Ring,
                HairColour::White,
                Beard::Full,
                Mark::None,
                Skin::Fair,
                Eyes::Blue,
            ),
            Some(B::Necromancer) => look(
                WomanLean,
                Face::Crone,
                Hair::Mane,
                HairColour::White,
                Beard::None,
                Mark::Ink,
                Skin::Pale,
                Eyes::Grey,
            ),
            None => look(
                ManLean,
                Face::Square,
                Hair::Shaggy,
                HairColour::Brown,
                Beard::None,
                Mark::None,
                Skin::Fair,
                Eyes::Blue,
            ),
        }
    }

    /// Somebody at random. The clothes keep the colours of the background.
    pub fn roll(rng: &mut Rng, background: Option<Background>) -> Look {
        let (cloth, cloak) = background.map_or_else(
            || (rng.choose(&Dye::ALL), rng.choose(&Dye::ALL)),
            |b| b.def().cloth,
        );
        let body = rng.choose(Body::ALL);
        let woman = body.woman();
        let face = rng.choose(Face::choices(woman));
        let old = matches!(face, Face::Old | Face::Crone);
        let hair = loop {
            let hair = rng.choose(Hair::ALL);
            // A bald crown on a woman, or a wild one on everybody, is a
            // thing to pick and not to be given.
            if !(woman && matches!(hair, Hair::Ring | Hair::Shaven)) {
                break hair;
            }
        };
        let colour = if old {
            rng.choose(&[HairColour::Grey, HairColour::White])
        } else {
            HairColour::ALL[rng.below_incl(4) as usize]
        };
        let beard = if woman || rng.percent(40) {
            Beard::None
        } else {
            rng.choose(Beard::ALL)
        };
        let mark = if rng.percent(75) {
            Mark::None
        } else {
            rng.choose(Mark::ALL)
        };
        Look {
            body,
            face,
            hair,
            colour,
            beard,
            mark,
            skin: rng.choose(Skin::ALL),
            eyes: rng.choose(Eyes::ALL),
            cloth,
            cloak,
        }
    }

    /// The look of somebody else, always the same for the same number.
    pub fn stranger(number: u64, background: Option<Background>) -> Look {
        Self::roll(&mut Rng::new(number ^ 0x0100_CED0_F00D), background)
    }

    /// Takes a body and, if it is of the other sex, a head to go with it.
    pub fn with_body(mut self, body: Body) -> Look {
        if body.woman() != self.body.woman() {
            let at = Face::choices(self.body.woman())
                .iter()
                .position(|f| *f == self.face)
                .unwrap_or(0);
            self.face = Face::choices(body.woman())[at];
            if body.woman() {
                self.beard = Beard::None;
            }
        }
        self.body = body;
        self
    }
}

impl World {
    pub fn look(&self) -> Look {
        self.look
    }

    /// What was picked for a looter who has just been made: their clothes
    /// take its colours.
    pub fn set_look(&mut self, look: Look) {
        self.look = look;
        self.dye_the_kit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_look_has_a_head_of_its_own_sex() {
        let mut rng = Rng::new(3);
        let mut met = std::collections::HashSet::new();
        for b in Background::ALL.map(Some).into_iter().chain([None]) {
            let first = Look::of(b);
            assert!(Face::choices(first.body.woman()).contains(&first.face));
            for _ in 0..60 {
                let l = Look::roll(&mut rng, b);
                assert!(Face::choices(l.body.woman()).contains(&l.face), "{l:?}");
                assert!(!l.body.woman() || l.beard == Beard::None);
                if let Some(b) = b {
                    assert_eq!((l.cloth, l.cloak), b.def().cloth);
                }
                met.insert(l);
            }
        }
        assert!(met.len() > 500, "{} different of 600", met.len());
    }

    #[test]
    fn another_body_keeps_the_rest() {
        let knight = Look::of(Some(Background::Knight));
        let man = knight.with_body(Body::ManHeavy);
        assert_eq!(man.face, Face::Broad);
        assert_eq!((man.hair, man.colour), (knight.hair, knight.colour));
        assert_eq!(man.with_body(Body::ManLean).face, Face::Broad);
        assert_eq!(man.with_body(Body::WomanStrong), knight);
        for b in Body::ALL {
            assert_eq!(Body::of(b.woman(), b.build()), *b);
        }
    }

    #[test]
    fn a_stranger_looks_the_same_every_time() {
        let b = Some(Background::Ranger);
        assert_eq!(Look::stranger(12, b), Look::stranger(12, b));
        assert_ne!(Look::stranger(12, b), Look::stranger(13, b));
    }

    #[test]
    fn the_kit_is_in_the_colours_that_were_picked() {
        let b = Background::Knight;
        let mut w = World::new_practice(7, "Ysolde", b.character(), Some(b));
        assert_eq!(w.look(), Look::of(Some(b)));
        let look = Look {
            cloak: Dye::Blue,
            ..w.look()
        };
        w.set_look(look);
        let coat = w.player().equipment[crate::EquipSlot::Over.index()].unwrap();
        assert_eq!(w.item(coat).display_name(), "blue surcoat");
        let w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert_eq!(w.look(), look);
    }
}
