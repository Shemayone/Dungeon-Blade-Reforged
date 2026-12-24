//! Open graves, with their dead in them or gone. The sheet is
//! `structures/graves.png`, drawn by tools/art/remains.py: pairs in the
//! order of its FRAMES. A shut grave looks as it always has, and so does
//! an open one of the maze with its bones still in it.

use dungeon_core::{OpenState, StructureId, StructureKind, World};
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::art::Art;

/// The level under the turf, where the mounds have their crypts.
const CRYPTS: usize = 1;

/// Which pair of the sheet a grave is, if it is one of them.
pub(crate) fn frame(world: &World, id: StructureId) -> Option<u32> {
    let st = world.structure(id);
    let open = st.state == OpenState::Open || st.broken;
    let bones = world.shows_bones(id);
    if st.kind == StructureKind::PitGrave {
        return Some(match (open, bones) {
            (false, _) => 12 + u32::from(st.progress().is_some_and(|p| p >= 0.4)),
            (true, true) => 14,
            (true, false) => 15,
        });
    }
    if !open {
        return None;
    }
    let size = (st.pos.level == CRYPTS).then(|| {
        world
            .zone_at(st.pos)
            .checked_sub(1)
            .and_then(|n| world.mound_info(n as usize))
            .map_or(1, |m| u32::from(m.size).min(2))
    });
    match (st.kind, size, bones) {
        (StructureKind::Sarcophagus, Some(size), true) => Some(size),
        (StructureKind::Sarcophagus, Some(size), false) => Some(3 + size),
        (StructureKind::Coffin, _, false) => Some(6),
        (StructureKind::Sarcophagus, None, false) => Some(7),
        (StructureKind::Niche, Some(size), true) => Some(8 + size),
        (StructureKind::Niche, None, false) => Some(11),
        _ => None,
    }
}

pub(crate) fn draw(
    art: &Art,
    world: &World,
    c: &mut Gd<CanvasItem>,
    id: StructureId,
    hot: bool,
    at: Vector2,
) -> bool {
    frame(world, id).is_some_and(|n| art.sheet_pair(c, "structures/graves", n, hot, at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dungeon_core::field::{generate, FieldParams};

    #[test]
    fn every_open_grave_of_a_field_has_its_picture_with_and_without_bones() {
        let mut seen = std::collections::BTreeSet::new();
        // Not every field has a pit grave in it.
        for seed in 1..=8 {
            let mut w = generate(seed, &FieldParams::default());
            let graves: Vec<_> = w
                .structures()
                .filter(|(_, s)| {
                    s.pos.level == CRYPTS
                        && matches!(
                            s.kind,
                            StructureKind::Sarcophagus
                                | StructureKind::Niche
                                | StructureKind::PitGrave
                        )
                })
                .map(|(id, _)| id)
                .collect();
            assert!(graves.len() > 20);
            for id in graves {
                w.open_grave_for_test(id);
                seen.extend(frame(&w, id));
            }
            if seen.contains(&14) {
                break;
            }
        }
        assert!(seen.iter().all(|n| *n < 16));
        assert!(seen.contains(&0) && seen.contains(&14), "{seen:?}");
    }
}
