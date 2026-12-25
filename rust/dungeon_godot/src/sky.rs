//! The sky over the open country and the burial fields, drawn on the ground
//! under it by `sky.gdshader`: shadows of clouds, the colour of the hour,
//! gusts, morning haze and falling rain. None of it is in the rules.

use dungeon_core::flora::LandSound;
use dungeon_core::light::{DAY_TURNS, FULL_LIGHT, NIGHT_TURNS};
use dungeon_core::road::Weather;
use dungeon_core::World;
use godot::classes::{control::MouseFilter, Camera2D, ColorRect, Shader, ShaderMaterial};
use godot::prelude::*;

use crate::art::Art;
use crate::paint::TILE;

pub(crate) struct Sky {
    pub layer: Gd<ColorRect>,
    material: Gd<ShaderMaterial>,
    look: Option<Look>,
}

/// What the shader is told.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    shadow: f32,
    cover: f32,
    pace: f32,
    /// Red, green, blue and how much of it there is.
    hour: [f32; 4],
    haze: f32,
    rain: f32,
    gusts: f32,
}

/// The colour that lies over the land, by the turn of the day: the hour it
/// is at its fullest and what it is. Between two of them it goes over.
const HOURS: [(f32, [f32; 4]); 8] = [
    (0., [0.98, 0.62, 0.38, 0.13]),
    (420., [0.98, 0.78, 0.46, 0.08]),
    (1100., [1.0, 0.9, 0.6, 0.0]),
    (2300., [1.0, 0.8, 0.45, 0.0]),
    (3100., [1.0, 0.62, 0.26, 0.11]),
    (3480., [0.86, 0.36, 0.26, 0.15]),
    (3700., [0.24, 0.24, 0.56, 0.12]),
    (8300., [0.16, 0.22, 0.46, 0.10]),
];

fn hour(turn: u64) -> [f32; 4] {
    let whole = (DAY_TURNS + NIGHT_TURNS) as f32;
    let at = (turn % (DAY_TURNS + NIGHT_TURNS)) as f32;
    let next = HOURS
        .iter()
        .position(|(t, _)| *t > at)
        .unwrap_or(HOURS.len());
    let (from, a) = HOURS[(next + HOURS.len() - 1) % HOURS.len()];
    let (to, b) = HOURS.get(next).copied().unwrap_or((whole, HOURS[0].1));
    let part = (at - from) / (to - from);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
}

impl Look {
    fn of(world: &World) -> Option<Self> {
        let here = world.player().pos;
        let weather = world.weather_here()?;
        if world.at_camp() || here.level != 0 {
            return None;
        }
        let day = world.ambient_light(0) as f32 / FULL_LIGHT as f32;
        let mut look = Self {
            shadow: 0.,
            cover: 0.38,
            pace: 9.,
            hour: hour(world.turn()),
            haze: 0.,
            rain: 0.,
            gusts: 0.,
        };
        match weather {
            // The fog has a layer of its own, over everything.
            Weather::Fog => return None,
            Weather::Clear => look.shadow = 0.24 * day,
            Weather::Wind => {
                look.shadow = 0.28 * day;
                look.cover = 0.55;
                look.pace = 46.;
                look.gusts = 0.10 + 0.16 * day;
            }
            Weather::Rain => {
                look.rain = 1.;
                // Grey is all the colour there is.
                look.hour = [0.30, 0.36, 0.44, 0.20];
            }
        }
        let at = world.turn() % (DAY_TURNS + NIGHT_TURNS);
        let early = 1. - at as f32 / 620.;
        let wet = match world.land_sound(here) {
            Some(LandSound::Marsh | LandSound::Water) => 0.5,
            Some(LandSound::Wood) => 0.3,
            _ => 0.18,
        };
        if early > 0. && weather == Weather::Clear {
            look.haze = wet * early;
        }
        Some(look)
    }
}

impl Sky {
    pub fn new(art: &Art) -> Option<Self> {
        let clouds = art.sheet("surface/clouds")?;
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&try_load::<Shader>("res://sky.gdshader").ok()?);
        material.set_shader_parameter("clouds", &clouds.to_variant());
        let mut layer = ColorRect::new_alloc();
        layer.set_name("Sky");
        layer.set_material(&material);
        layer.set_mouse_filter(MouseFilter::IGNORE);
        layer.hide();
        Some(Self {
            layer,
            material,
            look: None,
        })
    }

    pub fn line(&self) -> Option<String> {
        self.look.map(|l| format!("{l:?}"))
    }

    /// Whether the rain is drawn here, and not by the turn.
    pub fn rains(&self) -> bool {
        self.layer.is_visible()
    }

    pub fn update(&mut self, world: &World) {
        let look = Look::of(world);
        self.look = look;
        self.layer.set_visible(look.is_some());
        let Some(look) = look else {
            return;
        };
        let [r, g, b, a] = look.hour;
        let mut set = |name: &str, value: f32| {
            self.material
                .set_shader_parameter(name, &value.to_variant());
        };
        set("shadow", look.shadow);
        set("cover", look.cover);
        set("pace", look.pace);
        set("haze", look.haze);
        set("rain", look.rain);
        set("gusts", look.gusts);
        self.material
            .set_shader_parameter("hour", &Vector4::new(r, g, b, a).to_variant());
    }

    pub fn fit(&mut self, camera: &Gd<Camera2D>) {
        if self.layer.is_visible() {
            let size =
                camera.get_viewport_rect().size / camera.get_zoom() + Vector2::splat(2.0 * TILE);
            self.layer.set_size(size);
            self.layer
                .set_position(camera.get_screen_center_position() - size / 2.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colour_of_the_hour_goes_round_without_a_jump() {
        let day = DAY_TURNS + NIGHT_TURNS;
        for turn in 0..day {
            let (a, b) = (hour(turn), hour(turn + 1));
            for i in 0..4 {
                assert!((a[i] - b[i]).abs() < 0.01, "turn {turn}");
            }
            assert!(a[3] < 0.2);
        }
        assert_eq!(hour(0), hour(day));
    }
}
