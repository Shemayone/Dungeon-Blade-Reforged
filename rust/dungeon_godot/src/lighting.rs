//! Sprite lighting. Keep the two strongest distinct lights at each visible
//! cell. The GPU can then shade the pixels between cell centres without
//! filtering across a wall or a gap in sight.

use dungeon_core::light::{Light, LightKind, SIGHT_RADIUS};
use dungeon_core::{GridPos, World};
use godot::classes::{image::Format, Image, ImageTexture, Shader, ShaderMaterial};
use godot::prelude::*;

use crate::paint::TILE;

const SIDE: i32 = SIGHT_RADIUS * 2 + 1;

fn insert(pair: &mut [Option<Light>; 2], cell: GridPos, source: Light) {
    // Shadowcasting can reach the same cell from two quadrants.
    if pair.contains(&Some(source)) {
        return;
    }
    let mut candidate = Some(source);
    for slot in pair {
        if candidate.map(|s| s.brightness(cell)) > slot.map(|s| s.brightness(cell)) {
            std::mem::swap(slot, &mut candidate);
        }
    }
}

/// Adjacent texels give the offset to each source, its reach and its kind.
/// A zero reach means no light. The high bit of the kind marks surfaces
/// that are lit but cannot receive a floor shadow (see local_light.gdshaderinc).
fn light_map(world: &World, corner: GridPos) -> Option<Vec<u8>> {
    let sky = world.ambient_light(corner.level);
    let mut cells = vec![[None; 2]; (SIDE * SIDE) as usize];
    let mut lit = false;
    world.cast_lights(|cell, source| {
        let (x, y) = (cell.x - corner.x, cell.y - corner.y);
        if (0..SIDE).contains(&x)
            && (0..SIDE).contains(&y)
            && world.is_visible(cell)
            && world.sight().brightness(cell) > sky
        {
            insert(&mut cells[(y * SIDE + x) as usize], cell, source);
            lit = true;
        }
    });
    if !lit {
        return None;
    }
    let mut bytes = vec![0; cells.len() * 8];
    for (i, pair) in cells.into_iter().enumerate() {
        if pair[0].is_none() {
            continue;
        }
        let cell = corner.offset(i as i32 % SIDE, i as i32 / SIDE);
        let wall = world.blocks_sight(cell);
        for (n, source) in pair.into_iter().flatten().enumerate() {
            let at = i * 8 + n * 4;
            bytes[at] = (128 + source.pos.x - cell.x) as u8;
            bytes[at + 1] = (128 + source.pos.y - cell.y) as u8;
            bytes[at + 2] = source.reach as u8;
            bytes[at + 3] = (u8::from(wall) << 7)
                | match source.kind {
                    LightKind::Flame => 1,
                    LightKind::Lamp => 2,
                    LightKind::Corpse => 3,
                };
        }
    }
    Some(bytes)
}

pub(crate) struct Lighting {
    pub material: Gd<ShaderMaterial>,
    pub shadows: Option<Gd<ShaderMaterial>>,
    texture: Gd<ImageTexture>,
    hand: f32,
}

impl Lighting {
    /// Called when sight changes, never for camera motion or flicker.
    /// The camp has its own painted lights. Full daylight needs no shading.
    pub fn update(previous: Option<Self>, world: &World) -> Option<Self> {
        let here = world.player().pos;
        let sky = world.ambient_light(here.level);
        if world.at_camp() || sky >= 6 {
            return None;
        }
        let corner = here.offset(-SIGHT_RADIUS, -SIGHT_RADIUS);
        let bytes = light_map(world, corner)?;
        let image = Image::create_from_data(
            SIDE * 2,
            SIDE,
            false,
            Format::RGBA8,
            &PackedByteArray::from(bytes.as_slice()),
        )?;
        let mut lights = if let Some(mut lights) = previous {
            lights.texture.update(&image);
            lights
        } else {
            let texture = ImageTexture::create_from_image(&image)?;
            let make = |path: &str| {
                let mut material = ShaderMaterial::new_gd();
                material.set_shader(&try_load::<Shader>(path).ok()?);
                material.set_shader_parameter("sources", &texture.to_variant());
                material.set_shader_parameter("tile_size", &TILE.to_variant());
                Some(material)
            };
            Self {
                material: make("res://sprite_light.gdshader")?,
                shadows: make("res://cast_shadow.gdshader"),
                texture,
                hand: 0.,
            }
        };
        let origin = Vector2::new(corner.x as f32, corner.y as f32);
        let looter = Vector2::new(here.x as f32, here.y as f32);
        for material in std::iter::once(&mut lights.material).chain(lights.shadows.iter_mut()) {
            material.set_shader_parameter("origin", &origin.to_variant());
            material.set_shader_parameter("sky", &(sky as f32 / 6.).to_variant());
            material.set_shader_parameter("looter", &looter.to_variant());
        }
        let veiled = f32::from(u8::from(world.hexagon().is_some() && here.level == 0));
        let material = &mut lights.material;
        material.set_shader_parameter("veiled", &veiled.to_variant());
        Some(lights)
    }

    /// An attack can turn the painted figure without changing sight. Move
    /// the apparent flame in both shaders without rebuilding the light map.
    pub fn follow_hand(&mut self, world: &World, facing_right: bool) {
        let hand = world.carried_light().map_or(0.0f32, |id| {
            // The lamp in a helm is in the middle, whichever way it looks.
            if world.player().equipment[dungeon_core::EquipSlot::Head.index()] == Some(id) {
                return 0.0;
            }
            let main = world.player().equipment[dungeon_core::EquipSlot::MainHand.index()];
            if (main == Some(id)) == facing_right {
                0.26
            } else {
                -0.26
            }
        });
        if self.hand != hand {
            self.hand = hand;
            self.material
                .set_shader_parameter("hand", &hand.to_variant());
            if let Some(material) = &mut self.shadows {
                material.set_shader_parameter("hand", &hand.to_variant());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_lights_keep_two_distinct_directions_in_brightness_order() {
        let cell = GridPos::new(1, 10, 4);
        let flame = Light {
            pos: cell.offset(3, 0),
            reach: 7,
            kind: LightKind::Flame,
        };
        let lamp = Light {
            pos: cell.offset(-4, 0),
            reach: 6,
            kind: LightKind::Lamp,
        };
        let cold = Light {
            pos: cell,
            reach: 6,
            kind: LightKind::Corpse,
        };
        let mut pair = [None; 2];
        for source in [lamp, flame, flame, cold, lamp, cold] {
            insert(&mut pair, cell, source);
        }
        assert_eq!(pair, [Some(cold), Some(flame)]);
    }
}
