shader_type canvas_item;
render_mode unshaded;

#include "res://local_light.gdshaderinc"

// 1 in the open country, where a veil over the tiles is the dark of the
// night. There a light only adds, and is nothing at its edge.
uniform float veiled = 0.0;

varying vec2 world_pixel;
varying vec4 tint;

void vertex() {
    world_pixel = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
    tint = COLOR;
}

// Use painted highlights as raised edges. Transparent pixels fall away at
// a silhouette. Clamp all taps to the current frame of the sprite strip.
float relief(sampler2D art, vec2 uv, vec4 bounds) {
    vec4 ink = texture(art, clamp(uv, bounds.xy, bounds.zw));
    return ink.a * (0.28 + dot(ink.rgb, vec3(0.25, 0.6, 0.15)));
}

vec3 illuminate(vec4 source, vec2 pixel, vec3 normal, vec3 albedo, float gloss) {
    float kind = mod(source.w, 128.0);
    bool cold = kind == 3.0;
    float flutter = flutter_amount(kind);
    float wave = flame_wave(source.xy);
    vec2 delta = light_position(source.xy, flutter, wave) - pixel;
    vec3 light = normalize(vec3(delta, 1.45));
    float diffuse = max(dot(normal, light), 0.0);
    float shine = max(dot(normal, normalize(light + vec3(0.0, 0.0, 1.0))), 0.0);
    // Warm brass and pale metal catch small sharp glints. Dark stone
    // picks up broad, soft light across the bevels and mortar.
    vec3 colour = cold ? vec3(0.40, 0.92, 0.96) : vec3(1.0, 0.65, 0.30);
    float glint = gloss * pow(shine, 24.0);
    float power = light_power(source.z, length(delta), flutter, wave);
    float bevel = smoothstep(0.0, 0.18, max(albedo.r, albedo.g)) * diffuse;
    return power * colour * (albedo * (0.42 + 0.55 * diffuse) + 0.065 * bevel + 0.16 * glint);
}

void fragment() {
    vec2 pixel = (floor(world_pixel) + 0.5) / tile_size;
    vec2 cell = floor(pixel);
    float facing = sign(dFdx(UV.x));
    // Keep primitives, coloured annotations and cells outside sight unchanged.
    if (TEXTURE_PIXEL_SIZE.x < 1.0 && tint.rgb == vec3(1.0) && COLOR.a > 0.0) {
        vec4 first = local_light(cell, 0);
        if (first.z > 0.0) {
            vec2 dx = vec2(TEXTURE_PIXEL_SIZE.x * facing, 0.0);
            vec2 dy = vec2(0.0, TEXTURE_PIXEL_SIZE.y);
            vec4 bounds = frame_bounds(REGION_RECT, TEXTURE_PIXEL_SIZE);
            vec3 normal = normalize(vec3(
                relief(TEXTURE, UV - dx, bounds) - relief(TEXTURE, UV + dx, bounds),
                relief(TEXTURE, UV - dy, bounds) - relief(TEXTURE, UV + dy, bounds), 0.48));
            vec3 ink = COLOR.rgb;
            float brass = smoothstep(0.12, 0.42, ink.r - ink.b) * smoothstep(0.20, 0.55, ink.g);
            float pale = smoothstep(0.42, 0.78, min(ink.r, min(ink.g, ink.b)));
            float gloss = max(brass, pale);
            vec3 direct = illuminate(first, pixel, normal, ink, gloss);
            vec4 other = local_light(cell, 1);
            if (other.z > 0.0) {
                vec3 extra = illuminate(other, pixel, normal, ink, gloss);
                direct = max(direct, extra) + 0.22 * min(direct, extra);
            }
            vec3 night = vec3(0.46, 0.52, 0.68);
            if (veiled > 0.0) {
                float power = light_power(first.z, distance(first.xy, pixel), 0.0, 0.0);
                night = mix(vec3(1.0), night, clamp(power * 1.4, 0.0, 1.0));
            }
            vec3 lit = ink * night + direct;
            // Roll bright colours off gently so faces and blades retain
            // their painted detail even when directly under a torch.
            vec3 hot = max(lit - 0.62, vec3(0.0));
            lit -= hot * hot / (hot + 0.38);
            COLOR.rgb = mix(lit, ink, sky);
        }
    }
}
