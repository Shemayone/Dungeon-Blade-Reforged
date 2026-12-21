shader_type canvas_item;
render_mode unshaded;

#include "res://local_light.gdshaderinc"

varying flat vec2 feet;
varying flat vec2 pivot;
varying vec2 world_pixel;

void vertex() {
    // The local origin is the point of contact. Expand the draw area to
    // fit a shadow in any direction, leaving the atlas frame unchanged.
    vec2 corner = step(vec2(0.0), VERTEX);
    pivot = corner - VERTEX / tile_size;
    feet = MODEL_MATRIX[3].xy / tile_size;
    VERTEX = (corner - 0.5) * 3.6 * tile_size;
    world_pixel = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

float mask_at(sampler2D art, vec2 uv, vec4 bounds) {
    return texture(art, clamp(uv, bounds.xy, bounds.zw)).a;
}

// Inverse projection from the floor into one frame of the original sheet.
// The silhouette widens and its edge softens towards the tip.
float silhouette(sampler2D art, vec4 frame, vec2 texel, vec2 offset, vec2 ray, float facing) {
    float distance_to_light = max(length(ray), 0.01);
    vec2 axis = ray / distance_to_light;
    float along = dot(offset, axis);
    float across = dot(offset, vec2(axis.y, -axis.x));
    float height = along / min(1.55, 0.73 + 0.32 * distance_to_light);
    vec2 point = pivot + vec2(facing * across / (0.85 + 0.42 * height), -height);
    if (any(lessThan(point, vec2(0.0))) || any(greaterThan(point, vec2(1.0)))) {
        return 0.0;
    }
    vec2 uv = frame.xy + point * frame.zw;
    vec4 bounds = frame_bounds(frame, texel);
    vec2 blur = (0.012 + 0.042 * max(height, 0.0)) * frame.zw;
    float alpha = 0.36 * mask_at(art, uv, bounds)
        + 0.16 * (mask_at(art, uv + vec2(blur.x, 0.0), bounds)
        + mask_at(art, uv - vec2(blur.x, 0.0), bounds)
        + mask_at(art, uv + vec2(0.0, blur.y), bounds)
        + mask_at(art, uv - vec2(0.0, blur.y), bounds));
    return alpha * (1.0 - 0.64 * max(height, 0.0));
}

void fragment() {
    vec2 pixel = (floor(world_pixel) + 0.5) / tile_size;
    vec2 cell = floor(pixel);
    vec2 caster = floor(feet - pivot + 0.5);
    // UVs can be clamped flat at the edge of a draw. A zero multiplier
    // would repeat the centre column of the sprite across the floor.
    float facing = dFdx(UV.x) < 0.0 ? -1.0 : 1.0;
    vec4 first = local_light(cell, 0);
    if (first.z == 0.0 || first.w >= 128.0) {
        discard;
    }
    vec4 a = local_light(caster, 0);
    vec4 b = local_light(caster, 1);
    if (a.z == 0.0) {
        discard;
    }
    a.w = mod(a.w, 128.0);
    b.w = mod(b.w, 128.0);
    vec2 offset = pixel - feet;
    float blocked = 0.0;
    float total = 0.0;
    for (int i = 0; i < 2; i++) {
        vec4 source = i == 0 ? first : local_light(cell, 1);
        if (source.z == 0.0) {
            break;
        }
        float flutter = flutter_amount(source.w);
        float wave = flame_wave(source.xy);
        vec2 light = light_position(source.xy, flutter, wave);
        float power = light_power(source.z, distance(light, pixel), flutter, wave);
        total += power;
        // The same light must reach the caster and receiver, even when
        // their two strongest sources are in a different order.
        if (source == a || source == b) {
            // A lit brazier cannot cast its own silhouette.
            if (floor(source.xy) == caster && caster != looter) {
                continue;
            }
            blocked += power * silhouette(TEXTURE, REGION_RECT, TEXTURE_PIXEL_SIZE,
                offset, feet - light, facing);
        }
    }
    float contact = 1.0 - smoothstep(0.0, 1.0, length(offset * vec2(2.6, 6.5)));
    float shade = max(0.46 * contact, 0.62 * blocked / (total + 0.14));
    COLOR = vec4(0.015, 0.012, 0.045, shade * (1.0 - sky));
}
