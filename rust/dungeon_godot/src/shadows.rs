//! A single layer between the cached ground and the figures. Reuse the
//! original alpha masks so poses, facing and open containers stay in sync.

use dungeon_core::{ActorId, ActorKind, GridPos, Scenery as Feature, StructureKind};
use godot::classes::{CanvasItem, INode2D, Node2D};
use godot::prelude::*;

use crate::art::{background_slug, Pose, WYRM_TILES};
use crate::game::Game;
use crate::paint::TILE;

#[derive(GodotClass)]
#[class(base=Node2D)]
pub(crate) struct Shadows {
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Shadows {
    fn init(base: Base<Node2D>) -> Self {
        Self { base }
    }

    fn draw(&mut self) {
        let Some(parent) = self.base().get_parent() else {
            return;
        };
        let game = parent.cast::<Game>();
        let game = game.bind();
        let Some((x0, y0, x1, y1)) = game.cells_in_view() else {
            return;
        };
        let world = &game.world;
        let level = world.player().pos.level;
        let mut canvas = self.to_gd().upcast::<CanvasItem>();
        // Allow for a silhouette entering the view from the next tile.
        for y in y0 - 1..=y1 {
            for x in x0 - 1..=x1 {
                let pos = GridPos::new(level, x, y);
                if !world.is_visible(pos) {
                    continue;
                }
                let Some(cell) = world.current_level().cell(x, y) else {
                    continue;
                };
                for &id in &cell.structures {
                    let st = world.structure(id);
                    let Some(base) = prop_base(st.kind) else {
                        continue;
                    };
                    if st.hidden || st.gone {
                        continue;
                    }
                    let at = anchor(&mut canvas, pos, Vector2::ZERO, base);
                    if let Some((sheet, pair)) = world.puzzle_sheet(id) {
                        game.art.sheet_pair(&mut canvas, sheet, pair, false, at);
                    } else if !crate::graves::draw(&game.art, world, &mut canvas, id, false, at)
                        && !crate::crypt::furnishing(&game.art, world, &mut canvas, st, false, at)
                    {
                        let laden = st.burial.is_some()
                            || st.container.is_some_and(|c| !world.container(c).is_empty());
                        game.art.structure(&mut canvas, st, laden, false, at);
                    }
                }
            }
        }
        for (i, beast, pos, offset) in game.beasts_stand() {
            let at = anchor(&mut canvas, pos, offset, 30.);
            game.art_of_beast(&mut canvas, i, beast, at, game.beast_faces_right(i));
        }
        if let Some((pos, offset)) = game.dog_stands() {
            let at = anchor(&mut canvas, pos, offset, 30.);
            game.art_of_dog(&mut canvas, at);
        }
        for (id, actor) in world.actors() {
            if matches!(
                actor.kind,
                ActorKind::MourningShade | ActorKind::Wraith | ActorKind::Poltergeist
            ) {
                continue;
            }
            let Some(figure) = game.figure(id) else {
                continue;
            };
            let pos = figure.tile;
            let over = if actor.kind == ActorKind::LichDragon {
                WYRM_TILES
            } else {
                1
            };
            if figure.pose == Pose::Fallen
                || !world.is_visible(pos)
                || !(x0 - over..x1 + over).contains(&pos.x)
                || !(y0 - 1..y1 + over).contains(&pos.y)
            {
                continue;
            }
            let at = anchor(&mut canvas, pos, figure.offset, 30.);
            if id == ActorId::PLAYER {
                if let Some((i, beast)) = game.mount() {
                    game.art_of_beast(&mut canvas, i, beast, at, figure.right);
                }
                let at = at + game.seat();
                // A single silhouette. Projecting each piece of armour would
                // multiply opacity anywhere the clothing overlaps the body.
                let look = world.background().map(background_slug);
                let name = look.as_deref().unwrap_or("wanderer");
                let frame = (game.anim_time * 6.) as u32;
                if game.mount().is_some() {
                    let bare = format!("{name}_bare");
                    let (c, right) = (&mut canvas, figure.right);
                    let look = [bare.as_str()];
                    game.art
                        .player_seated(c, at, right, frame, &look, figure.pose);
                } else if !game.art.player_dressed(
                    &mut canvas,
                    at,
                    figure.right,
                    frame,
                    &[&format!("{name}_bare")],
                    figure.pose,
                ) {
                    game.art.player(
                        &mut canvas,
                        at,
                        figure.right,
                        frame,
                        Some(name),
                        figure.pose,
                    );
                }
            } else {
                game.creature_sprite(&mut canvas, id, &figure, at);
            }
        }
    }
}

/// The transform origin is where the sprite meets the ground. The shader
/// projects the frame around this pivot, including any combat displacement.
fn anchor(canvas: &mut Gd<CanvasItem>, pos: GridPos, offset: Vector2, base: f32) -> Vector2 {
    let pivot = Vector2::new(TILE / 2., base);
    canvas.draw_set_transform(Vector2::new(pos.x as f32, pos.y as f32) * TILE + offset + pivot);
    -pivot
}

/// Feet of the painted objects in a 32-pixel tile. Wall fixtures, rugs,
/// remains and other flat details should never stand up like figures.
fn prop_base(kind: StructureKind) -> Option<f32> {
    use StructureKind::*;
    match kind {
        Sarcophagus | Coffin | Bridal(_) => Some(25.),
        Chest | Altar | OfferingTable | Plinth | Reliquary | Scales => Some(27.),
        Statue
        | PivotStatue
        | Throne
        | Urn
        | Brazier
        | Phylactery
        | MarkedPillar
        | CeilingProp
        | Scenery(Feature::StandingStone | Feature::CarvedStone) => Some(29.),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_raised_furnishings_cast_floor_shadows() {
        use StructureKind::*;
        for flat in [Mosaic, Flagstone, Remains, Niche, SecretDoor, Shaft] {
            assert_eq!(prop_base(flat), None);
        }
        for raised in [Sarcophagus, Chest, Statue, Urn, Brazier] {
            assert!(prop_base(raised).is_some_and(|y| (TILE * 0.5..TILE).contains(&y)));
        }
    }
}
