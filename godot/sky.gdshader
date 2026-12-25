shader_type canvas_item;
render_mode unshaded, blend_premul_alpha;

// The sky over the open country, as it lies on the ground: the shadows of
// clouds, the colour of the hour, haze over wet ground in the morning, and
// falling rain. The dark of the night is the veil over the tiles.
uniform sampler2D clouds : filter_linear, repeat_enable;
// How dark a cloud makes the ground, how much of the sky they cover, and
// how fast they go, in pixels a second.
uniform float shadow = 0.0;
uniform float cover = 0.4;
uniform float pace = 9.0;
// The light of the hour, and how much of it there is.
uniform vec4 hour = vec4(0.0);
uniform float haze = 0.0;
uniform float rain = 0.0;
uniform float gusts = 0.0;
varying vec2 world_pixel;

void vertex() {
    world_pixel = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

// Lays a colour over what is there already.
void lay(inout vec4 all, vec3 colour, float a) {
    all.rgb = all.rgb * (1.0 - a) + colour * a;
    all.a = all.a + a - all.a * a;
}

void fragment() {
    // Keep to the pixels of the grass, which the edges then follow.
    vec2 p = floor(world_pixel) + 0.5;
    vec4 all = vec4(0.0);
    if (shadow > 0.0) {
        vec2 drift = vec2(floor(TIME * pace), floor(TIME * pace * 0.31));
        float thick = texture(clouds, (p - drift) / 2300.0).r;
        thick += (texture(clouds, (p - drift * 1.4) / 610.0).r - 0.5) * 0.16;
        float a = smoothstep(1.0 - cover, 1.0 - cover + 0.13, thick);
        lay(all, vec3(0.03, 0.05, 0.12), shadow * round(a * 6.0) / 6.0);
    }
    if (gusts > 0.0) {
        // The grass turns its pale side up where a gust goes over it.
        vec2 q = vec2(p.x * 0.7 + p.y * 0.3 - floor(TIME * 210.0), p.y - p.x * 0.18);
        float band = texture(clouds, q / vec2(1500.0, 420.0)).r;
        float blade = step(0.72, hash(floor(p / vec2(3.0, 1.0))));
        lay(all, vec3(0.80, 0.84, 0.66), gusts * blade * smoothstep(0.80, 0.95, band));
    }
    if (haze > 0.0) {
        float low = texture(clouds, (p + vec2(floor(TIME * 5.0), 0.0)) / vec2(1100.0, 380.0)).r;
        float thread = texture(clouds, (p - vec2(floor(TIME * 8.0), 90.0)) / vec2(420.0, 130.0)).r;
        float a = smoothstep(0.48, 0.95, low * 0.72 + thread * 0.28);
        lay(all, vec3(0.80, 0.84, 0.82), haze * round(a * 7.0) / 7.0);
    }
    lay(all, hour.rgb, hour.a);
    if (rain > 0.0) {
        for (int n = 0; n < 2; n++) {
            float far = float(n);
            vec2 q = p + vec2(p.y * 0.24 + far * 37.0, 0.0);
            float column = floor(q.x / (5.0 + far * 2.0));
            float own = hash(vec2(column, far));
            float fall = q.y - TIME * (620.0 - far * 170.0) + own * 900.0;
            float gap = 190.0 + 120.0 * own;
            float row = floor(fall / gap);
            float along = fall - row * gap;
            float here = step(0.42, hash(vec2(column, row + far * 91.0)));
            float edge = q.x - column * (5.0 + far * 2.0);
            float line = step(edge, 1.0) * step(along, 17.0 - far * 6.0) * here;
            lay(all, vec3(0.74, 0.80, 0.88), rain * line * (0.42 - far * 0.16));
        }
    }
    COLOR = all;
}
