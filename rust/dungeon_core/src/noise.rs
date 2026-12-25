//! Noise: how loud a thing is and how far it carries.
//!
//! A noise is a flood from its source. Each tile along the way takes 1
//! off its loudness, a shut door 3 more, and one tile of wall may be
//! crossed for 6, once on any path. What is left when it reaches a
//! listener is compared with that listener's hearing threshold.

use std::collections::{BinaryHeap, HashMap};

/// What a tile is to a sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Passage {
    Open,
    /// A shut door.
    Door,
    /// Solid: wall, rock, the earth of a mound.
    Wall,
}

/// Loss for each tile travelled.
pub const TILE_LOSS: i32 = 1;
/// Further loss through a shut door.
pub const DOOR_LOSS: i32 = 3;
/// Loss through one tile of wall.
pub const WALL_LOSS: i32 = 6;
/// Further loss down or up a stair.
pub const STAIR_LOSS: i32 = 2;
/// Loudness at which the looter hears something.
pub const PLAYER_HEARING: i32 = 2;

/// How loud the things a looter does are.
pub mod loud {
    pub const SNEAK: i32 = 1;
    pub const HANDLE: i32 = 1;
    pub const WALK: i32 = 2;
    pub const DOOR: i32 = 2;
    pub const SEARCH: i32 = 2;
    pub const DRAG: i32 = 3;
    pub const FIGHT: i32 = 6;
    pub const FORCE: i32 = 6;
    pub const CALL: i32 = 6;
    pub const BREAK_CHEST: i32 = 7;
    pub const SCREAM: i32 = 7;
}

/// What a noise is, for the log and for the sound that plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Sound {
    Step,
    SneakStep,
    Stairs,
    DoorOpen,
    DoorClose,
    DoorStuck,
    DoorBurst,
    LidOpen,
    LidClose,
    StoneLid,
    WoodBreak,
    ItemTake,
    ItemDrop,
    FlameLit,
    FlameOut,
    LampFill,
    Swing,
    SwingHeavy,
    Miss,
    HitFlesh,
    HitBone,
    BowShot,
    ArrowHit,
    Hurt,
    BodyFall,
    Death,
    RatScurry,
    RatSqueak,
    BoneRattle,
    BoneCollapse,
    ShamblerDrag,
    ShamblerGroan,
    Bandage,
    PickStrike,
    ShovelDig,
    CrowbarPry,
    GateLift,
    CapstoneCrack,
    WallBreak,
    RubbleFall,
    RopeDrop,
    RopeClimb,
    /// Fired clay breaking.
    PotBreak,
    /// A trap letting go.
    TrapSpring,
    PitOpen,
    BladeTrap,
    DartTrap,
    GasHiss,
    CurseToll,
    LockTurn,
    SpikeDriven,
    /// Many legs, very quick.
    SpiderSkitter,
    BeetleClick,
    /// A ghoul's snarl as it lunges.
    GhoulSnarl,
    ShadeMoan,
    WraithShriek,
    /// Stone feet.
    WardenStep,
    /// A warden stirring as its threshold is crossed.
    WardenWake,
    /// Grave mold bursting into spores.
    MoldPuff,
    /// The cues below are played and never heard by anything in the
    /// field: they come with what the looter does, not as noise.
    RiteCast,
    RiteFail,
    BloodPrice,
    BlackFire,
    Ward,
    Unseal,
    /// Coins or small metal goods gathered up.
    Coins,
    /// Iron let fall on stone.
    MetalDrop,
    /// Something worth remembering in the hand.
    NotableFind,
    /// A sword shouting.
    SwordShout,
    /// Hooves at a run.
    Hooves,
    /// A hind giving the alarm.
    DeerBark,
    /// A hind foot drummed on the ground.
    RabbitThump,
    FoxYelp,
    /// A boar's warning, and its squeal as it comes or goes.
    BoarGrunt,
    BoarSqueal,
    /// A hand bell, rung on purpose.
    Bell,
    /// The barrow hound giving tongue.
    HoundHowl,
    /// The keener.
    Keening,
    /// Fire in something that moves, and water on it.
    EmberHiss,
    /// A pack taking up the howl, and a wolf coming in.
    WolfHowl,
    WolfSnarl,
    BearRoar,
    /// A heavy bird getting up.
    WingBeat,
    /// The looter's own dog.
    DogGrowl,
    DogBark,
    DogWhine,
    /// A sheep, about nothing much.
    Bleat,
    /// The looter's horse, and the mule.
    Whinny,
    Bray,
    /// A crossbow let off, one being drawn, and a stone leaving a sling.
    CrossbowShot,
    CrossbowWind,
    SlingShot,
}

impl Sound {
    /// How the log names the sound when its maker is out of sight.
    pub fn heard_as(self) -> &'static str {
        match self {
            Self::Step | Self::SneakStep | Self::Stairs => "footsteps",
            Self::DoorOpen => "a door opening",
            Self::DoorClose => "a door closing",
            Self::DoorStuck | Self::DoorBurst => "a door being forced",
            Self::LidOpen | Self::LidClose => "a lid creaking",
            Self::StoneLid => "stone grinding on stone",
            Self::WoodBreak => "wood splintering",
            Self::ItemTake | Self::ItemDrop | Self::Bandage => "something being handled",
            Self::FlameLit | Self::FlameOut | Self::LampFill => "a flame catching",
            Self::Swing | Self::SwingHeavy | Self::Miss | Self::HitFlesh | Self::HitBone => {
                "fighting"
            }
            Self::BowShot | Self::ArrowHit => "a bowstring",
            Self::Hurt => "a cry of pain",
            Self::BodyFall | Self::Death => "something heavy falling",
            Self::RatScurry => "scurrying",
            Self::RatSqueak => "squealing",
            Self::BoneRattle => "the rattle of bone",
            Self::BoneCollapse => "a clatter of bones",
            Self::ShamblerDrag => "slow, dragging steps",
            Self::ShamblerGroan => "a wet groan",
            Self::PickStrike => "iron ringing on stone",
            Self::ShovelDig => "digging",
            Self::CrowbarPry => "iron scraping on stone",
            Self::GateLift => "iron shrieking in its grooves",
            Self::CapstoneCrack | Self::WallBreak | Self::RubbleFall => "stone falling",
            Self::RopeDrop | Self::RopeClimb => "a rope creaking",
            Self::PotBreak => "pottery breaking",
            Self::TrapSpring | Self::DartTrap => "a sharp snap",
            Self::PitOpen => "a floor giving way",
            Self::BladeTrap => "iron singing through the air",
            Self::GasHiss => "a long hiss",
            Self::CurseToll => "a bell, where there is no bell",
            Self::LockTurn => "a lock being worked",
            Self::SpikeDriven => "hammering",
            Self::SwordShout => "a voice like a struck bell",
            Self::SpiderSkitter => "something many-legged and quick",
            Self::BeetleClick => "a dry clicking",
            Self::GhoulSnarl => "a snarl",
            Self::ShadeMoan => "a long, falling moan",
            Self::WraithShriek => "a shriek that goes through you",
            Self::WardenStep => "stone feet",
            Self::WardenWake => "stone grinding awake",
            Self::MoldPuff => "a soft burst",
            Self::RiteCast | Self::RiteFail | Self::BloodPrice => "a low drone",
            Self::BlackFire => "a dull roar",
            Self::Ward | Self::Unseal => "a hum in the stone",
            Self::Coins => "coins",
            Self::MetalDrop => "iron on stone",
            Self::NotableFind => "something being handled",
            Self::Hooves => "hooves",
            Self::DeerBark => "a short, hoarse bark",
            Self::RabbitThump => "a thump on the ground",
            Self::FoxYelp => "a yelp",
            Self::BoarGrunt => "a low grunt",
            Self::BoarSqueal => "a squeal of rage",
            Self::Bell => "a small bell",
            Self::HoundHowl => "a hound howling",
            Self::Keening => "a woman crying for the dead",
            Self::WolfHowl => "wolves howling",
            Self::WolfSnarl => "a snarl",
            Self::BearRoar => "a roar",
            Self::WingBeat => "a clatter of wings",
            Self::DogGrowl | Self::DogBark | Self::DogWhine => "a dog",
            Self::EmberHiss => "a hiss of embers",
            Self::Bleat => "a sheep",
            Self::Whinny => "a horse",
            Self::Bray => "a mule",
            Self::CrossbowShot => "a hard, flat crack",
            Self::CrossbowWind => "the click of a ratchet",
            Self::SlingShot => "something whirled round in the air",
        }
    }
}

/// A sound for the front end to play that nothing in the field hears:
/// the drone of a rite, coins gathered up.
pub(crate) fn cue(events: &mut Vec<crate::world::Event>, sound: Sound, at: crate::geom::GridPos) {
    events.push(crate::world::Event::Sound { sound, at });
}

/// How far off a heard sound seems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Distance {
    Near,
    Far,
    Faint,
}

impl Distance {
    /// From what is left of the sound where it is heard.
    pub fn from_loudness(left: i32) -> Self {
        match left {
            i32::MIN..=2 => Self::Faint,
            3..=4 => Self::Far,
            _ => Self::Near,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Near => "near",
            Self::Far => "far off",
            Self::Faint => "faint",
        }
    }
}

/// Where a noise reached on one level and how loud it still was there.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct NoiseMap {
    loud: HashMap<(i32, i32), i32>,
}

impl NoiseMap {
    /// Loudness left at a tile; 0 where the sound did not reach.
    pub fn at(&self, x: i32, y: i32) -> i32 {
        self.loud.get(&(x, y)).copied().unwrap_or(0)
    }

    pub fn cells(&self) -> impl Iterator<Item = ((i32, i32), i32)> + '_ {
        self.loud.iter().map(|(k, v)| (*k, *v))
    }

    pub fn len(&self) -> usize {
        self.loud.len()
    }

    pub fn is_empty(&self) -> bool {
        self.loud.is_empty()
    }
}

/// Spreads a noise of `loudness` from `source` over the eight
/// neighbours, strongest first. The source tile hears it in full.
pub fn flood(source: (i32, i32), loudness: i32, passage: impl Fn(i32, i32) -> Passage) -> NoiseMap {
    let mut map = NoiseMap::default();
    if loudness <= 0 {
        return map;
    }
    // Every step costs one at the least, so a sound stays within a square
    // about its source and what is known of a tile can lie in a plain list.
    let side = 2 * loudness + 1;
    let at =
        |(x, y): (i32, i32)| ((y - source.1 + loudness) * side + x - source.0 + loudness) as usize;
    let tiles = (side * side) as usize;
    let mut asked: Vec<Option<Passage>> = vec![None; tiles];
    let mut passage = |x: i32, y: i32| *asked[at((x, y))].get_or_insert_with(|| passage(x, y));
    // Best loudness seen at a tile, apart for paths that have and have
    // not yet spent their one wall.
    let mut best = vec![0; tiles * 2];
    let slot = |tile: (i32, i32), walled: bool| at(tile) * 2 + usize::from(walled);
    let mut heap = BinaryHeap::new();
    best[slot(source, false)] = loudness;
    heap.push((loudness, source, false));
    while let Some((left, (x, y), walled)) = heap.pop() {
        if best[slot((x, y), walled)] > left {
            continue;
        }
        let through_wall = passage(x, y) == Passage::Wall;
        if !through_wall || (x, y) == source {
            let known = map.loud.entry((x, y)).or_insert(0);
            *known = (*known).max(left);
        }
        if left <= TILE_LOSS {
            continue;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let next = (x + dx, y + dy);
                let (loss, next_walled) = match passage(next.0, next.1) {
                    Passage::Open => (TILE_LOSS, walled),
                    Passage::Door => (TILE_LOSS + DOOR_LOSS, walled),
                    // One wall on a path, and never two in a row.
                    Passage::Wall if !walled && !through_wall => (WALL_LOSS, true),
                    Passage::Wall => continue,
                };
                let left = left - loss;
                if left <= 0 {
                    continue;
                }
                let known = &mut best[slot(next, next_walled)];
                if left > *known {
                    *known = left;
                    heap.push((left, next, next_walled));
                }
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map from rows of text: `#` wall, `+` shut door, anything else open.
    fn passage(rows: &'static [&'static str]) -> impl Fn(i32, i32) -> Passage {
        move |x, y| {
            let cell = rows
                .get(y as usize)
                .and_then(|r| r.as_bytes().get(x as usize))
                .copied();
            match cell {
                Some(b'#') | None => Passage::Wall,
                Some(b'+') => Passage::Door,
                Some(_) => Passage::Open,
            }
        }
    }

    #[test]
    fn sound_fades_by_one_a_tile_along_a_corridor() {
        let rows: &[&str] = &["##############", "#............#", "##############"];
        let map = flood((1, 1), 10, passage(rows));
        assert_eq!(map.at(1, 1), 10);
        assert_eq!(map.at(2, 1), 9);
        assert_eq!(map.at(6, 1), 5);
        assert_eq!(map.at(10, 1), 1);
        assert_eq!(map.at(11, 1), 0);
        // A pickaxe is heard by the dormant (threshold 5) at 5 tiles and
        // by a patrol (threshold 2) at 8.
        assert!(map.at(6, 1) >= 5 && map.at(7, 1) < 5);
        assert!(map.at(9, 1) >= 2 && map.at(10, 1) < 2);
    }

    #[test]
    fn a_shut_door_takes_three_more() {
        let rows: &[&str] = &["#########", "#...+...#", "#########"];
        let map = flood((1, 1), 10, passage(rows));
        assert_eq!(map.at(3, 1), 8);
        assert_eq!(map.at(4, 1), 4);
        assert_eq!(map.at(5, 1), 3);
        let open: &[&str] = &["#########", "#.......#", "#########"];
        assert_eq!(flood((1, 1), 10, passage(open)).at(5, 1), 6);
    }

    #[test]
    fn one_wall_is_crossed_for_six_and_two_are_not() {
        let rows: &[&str] = &["#########", "#..#..#.#", "#..#..#.#", "#########"];
        let map = flood((2, 1), 10, passage(rows));
        // Straight through the wall at x = 3: 10 - 6 for the wall, - 1
        // for the tile beyond.
        assert_eq!(map.at(4, 1), 3);
        assert_eq!(map.at(5, 1), 2);
        // Nothing gets through a second wall.
        assert_eq!(map.at(7, 1), 0);
        // And the wall itself is not somewhere to hear from.
        assert_eq!(map.at(3, 1), 0);
    }

    #[test]
    fn an_open_way_round_beats_the_wall_when_it_is_shorter() {
        let rows: &[&str] = &["#######", "#..#..#", "#.....#", "#######"];
        let map = flood((2, 1), 8, passage(rows));
        // Round the end of the wall: two diagonal steps.
        assert_eq!(map.at(4, 1), 6);
    }

    #[test]
    fn quiet_things_go_nowhere_and_loud_ones_stay_small() {
        let rows: &[&str] = &["....", "....", "...."];
        assert!(flood((1, 1), 0, passage(rows)).is_empty());
        assert_eq!(flood((1, 1), 1, passage(rows)).len(), 1);
        // The loudest sound there is, in the open: a square of radius 11.
        let open = |_: i32, _: i32| Passage::Open;
        let map = flood((0, 0), 12, open);
        assert_eq!(map.len(), 23 * 23);
        assert_eq!(Distance::from_loudness(2), Distance::Faint);
        assert_eq!(Distance::from_loudness(4), Distance::Far);
        assert_eq!(Distance::from_loudness(6), Distance::Near);
    }
}
