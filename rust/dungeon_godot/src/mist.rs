//! A single field of mist over the scenery and figures, below interface marks.

use dungeon_core::{light::FULL_LIGHT, road::Weather, World};
use godot::classes::{
    control::MouseFilter, image::Format, Camera2D, ColorRect, Image, ImageTexture, Shader,
    ShaderMaterial,
};
use godot::prelude::*;

use crate::{art::Art, paint::TILE};

pub(crate) struct Mist {
    pub layer: Gd<ColorRect>,
    material: Gd<ShaderMaterial>,
    sight: Gd<ImageTexture>,
}

impl Mist {
    pub fn new(art: &Art) -> Option<Self> {
        let banks = art.sheet("surface/mist")?;
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&try_load::<Shader>("res://mist.gdshader").ok()?);
        material.set_shader_parameter("banks", &banks.to_variant());
        material.set_shader_parameter("tile_size", &TILE.to_variant());
        let mut layer = ColorRect::new_alloc();
        layer.set_name("Mist");
        layer.set_material(&material);
        layer.set_mouse_filter(MouseFilter::IGNORE);
        layer.hide();
        Some(Self {
            layer,
            material,
            sight: ImageTexture::new_gd(),
        })
    }

    /// Rebuild the mask only when sight changes. Leave a dark border for
    /// clamped samples beyond the looter's reach, including off the map.
    pub fn update(&mut self, world: &World, center: Vector2) {
        let fog = !world.at_camp() && world.weather_here() == Some(Weather::Fog);
        self.layer.set_visible(fog);
        if !fog {
            return;
        }

        let here = world.player().pos;
        let reach = world.sight_reach(here.level).max(1);
        let pad = reach + 1;
        let side = pad * 2 + 1;
        let mut pixels = Vec::with_capacity((side * side) as usize);
        for y in -pad..=pad {
            for x in -pad..=pad {
                pixels.push(if world.is_visible(here.offset(x, y)) {
                    255
                } else {
                    0
                });
            }
        }
        let image = Image::create_from_data(
            side,
            side,
            false,
            Format::R8,
            &PackedByteArray::from(pixels.as_slice()),
        )
        .unwrap();
        if self.sight.get_width() == side {
            self.sight.update(&image);
        } else {
            self.sight.set_image(&image);
            self.material
                .set_shader_parameter("sight", &self.sight.to_variant());
        }
        let radius = reach as f32 * TILE;
        let sky = world.ambient_light(here.level) as f32 / FULL_LIGHT as f32;
        self.material
            .set_shader_parameter("looter", &center.to_variant());
        self.material
            .set_shader_parameter("reach", &radius.to_variant());
        self.material
            .set_shader_parameter("daylight", &sky.to_variant());
    }

    pub fn fit(&mut self, camera: &Gd<Camera2D>) {
        if self.layer.is_visible() {
            // Allow one tile of camera travel between the update and the draw.
            let size =
                camera.get_viewport_rect().size / camera.get_zoom() + Vector2::splat(2.0 * TILE);
            self.layer.set_size(size);
            self.layer
                .set_position(camera.get_screen_center_position() - size / 2.0);
        }
    }
}
