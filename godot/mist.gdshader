shader_type canvas_item;
render_mode unshaded;

uniform sampler2D banks : source_color, filter_nearest, repeat_enable;
uniform sampler2D sight : filter_linear, repeat_disable;
uniform vec2 looter;
uniform float tile_size;
uniform float reach;
uniform float daylight;
varying vec2 world_pixel;

void vertex() {
    world_pixel = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

void fragment() {
    // Keep the wind on the same pixel grid as the grass, even during a pan.
    vec2 p = floor(world_pixel) + 0.5;
    vec2 size = vec2(textureSize(banks, 0));
    vec3 heavy = texture(banks, (p - vec2(floor(TIME * 3.0), 0.0)) / size).rgb;
    vec3 wisps = texture(banks, (p + vec2(345.0 - floor(TIME * 7.0), 157.0)) / size).rgb;

    // Light crests reach farther into the clearing than the dark hollows.
    float d = distance(p, looter) / reach;
    float curl = dot(vec2(heavy.r, wisps.r) - 0.55, vec2(0.67, 0.54));
    float edge = d + curl * smoothstep(0.18, 0.58, d);
    float veil = 0.84 * smoothstep(0.33, 1.14, edge) + 0.13 * smoothstep(0.16, 0.81, d);
    // Sample between cell centres. Close up against a hill as well as
    // the outer rim, leaving the last visible tile's centre readable.
    vec2 step_uv = 1.0 / vec2(textureSize(sight, 0));
    vec2 uv = 0.5 + (p - looter) / tile_size * step_uv;
    float seen = texture(sight, uv).r;
    vec2 dx = vec2(step_uv.x * 0.85, 0.0);
    vec2 dy = vec2(0.0, step_uv.y * 0.85);
    float around = (texture(sight, uv - dx).r + texture(sight, uv + dx).r
                  + texture(sight, uv - dy).r + texture(sight, uv + dy).r) * 0.25;
    float open = smoothstep(0.41, 1.0, mix(seen, around, 0.65) - curl * 0.32);
    veil = mix(1.0, veil * smoothstep(0.20, 0.44, d), open);
    veil = min(veil, 1.0 - (0.27 - 0.18 * curl) * smoothstep(0.50, 1.0, seen));
    vec3 sky = mix(vec3(0.24, 0.30, 0.40), vec3(1.0), daylight);
    COLOR = vec4(mix(heavy, wisps, 0.32) * sky, round(veil * 16.0) / 16.0);
}
