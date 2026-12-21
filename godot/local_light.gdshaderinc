// Two RGBA8 records per visible tile, packed by lighting.rs.
// The high bit of the kind is set for walls and other light blockers.
uniform sampler2D sources : filter_nearest, repeat_disable;
uniform vec2 origin;
uniform float tile_size;
uniform float sky;
uniform vec2 looter;
uniform float hand;

// REGION_RECT is already in normalized UV coordinates on both renderers.
// Inset by half a texel to keep taps off the neighbouring frame.
vec4 frame_bounds(vec4 frame, vec2 texel) {
    return vec4(frame.xy + texel * 0.5, frame.xy + frame.zw - texel * 0.5);
}

vec4 local_light(vec2 cell, int slot) {
    ivec2 address = ivec2(cell - origin) * ivec2(2, 1) + ivec2(slot, 0);
    if (any(lessThan(address, ivec2(0))) || any(greaterThanEqual(address, textureSize(sources, 0)))) {
        return vec4(0.0);
    }
    vec4 source = round(texelFetch(sources, address, 0) * 255.0);
    source.xy += cell - 128.0 + 0.5;
    return source;
}

float flame_wave(vec2 centre) {
    float phase = dot(centre, vec2(3.1, 7.7));
    return 0.6 * sin(7.0 * TIME + phase) + 0.4 * sin(12.7 * TIME + phase);
}

float flutter_amount(float kind) {
    return kind == 3.0 ? 0.0 : (kind == 2.0 ? 0.25 : 1.0);
}

vec2 light_position(vec2 centre, float flutter, float wave) {
    if (flutter > 0.0 && floor(centre) == looter) {
        centre.x += hand;
    }
    return centre + flutter * vec2(wave * 0.075, -0.12);
}

float light_power(float reach, float distance_to_light, float flutter, float wave) {
    return (1.0 - smoothstep(0.0, reach + 0.6, distance_to_light)) * (1.0 + 0.045 * flutter * wave);
}
