shader_type canvas_item;
render_mode unshaded;
// Fog of war and drifting mist, over the whole map and a wide margin around it.

#include "world.gdshaderinc"

uniform sampler2D sight : filter_linear, repeat_disable; // r = explored, g = in view, eased
uniform float mist = 0.0;
uniform float flash = 0.0;

const vec3 INK = vec3(0.122, 0.106, 0.180);

varying vec2 world;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

// Old-map clouds: slow billows in a few inks, their crests drawn with a thin sepia line.
vec3 parchment(vec2 p) {
	vec2 drift = vec2(clock * 3.0, clock * 0.8);
	float warp = texture(noise_tex, (p - drift * 0.5) / 900.0).g;
	vec2 q = p + drift + vec2(warp * 260.0, warp * 90.0);
	float n = texture(noise_tex, q / vec2(1500.0, 1000.0)).r * 0.7 + texture(noise_tex, q / vec2(520.0, 340.0)).g * 0.3;
	n = clamp((n - 0.25) * 2.0, 0.0, 0.999) * 6.0;
	float band = floor(n);
	float f = fract(n);
	if (f > 0.72 && bayer(p) < (f - 0.72) * 2.6) {
		band += 1.0;
	}
	vec3 c = mix(vec3(0.158, 0.138, 0.216), vec3(0.268, 0.224, 0.290), band / 6.0);
	if (f < 0.045 && n > 1.0) {
		c = mix(c, vec3(0.478, 0.353, 0.282), 0.42);
	}
	return c;
}

void fragment() {
	vec2 p = floor(world) + 0.5;
	vec2 beyond = max(-p, p - map_px);
	float n = texture(noise_tex, p / 230.0 + vec2(clock * 0.004, 0.0)).r - 0.5;
	float n2 = texture(noise_tex, p / 80.0 - vec2(0.0, clock * 0.006)).g - 0.5;
	// A wide average turns the tile grid into a slope; noise then decides where on it the edge lies.
	vec2 s = texture(sight, p / map_px).rg * 2.0;
	for (int i = 0; i < 8; i++) {
		float a = float(i) * 0.7854 + 0.4;
		float r = (i & 1) == 0 ? 26.0 : 15.0;
		s += texture(sight, (p + vec2(cos(a), sin(a)) * r) / map_px).rg;
	}
	s *= 0.1;
	s.r = min(s.r, 1.0 - smoothstep(-24.0, 4.0, max(beyond.x, beyond.y)));
	float ragged = n * 0.42 + n2 * 0.18;
	float d = bayer(p);
	// The noise only counts along the edge, never in the open.
	vec2 slope = 4.0 * s * (1.0 - s);
	float hidden = 1.0 - smoothstep(0.66, 0.90, s.r + min(ragged * 1.3, 0.08) * slope.r + (d - 0.5) * 0.10 * slope.r);
	float dim = 1.0 - smoothstep(0.30, 0.75, s.g + (ragged * 0.6 + (d - 0.5) * 0.16) * slope.g);
	hidden = floor(hidden * 8.0 + 0.5) / 8.0;
	dim = floor(dim * 4.0 + 0.5) / 4.0;

	// Explored but out of view: sunk into dusk, always darker than what lies in view.
	vec4 c = vec4(vec3(0.115, 0.102, 0.165) * (0.25 + 0.75 * ambient), dim * 0.54);
	if (mist > 0.0) {
		float m = texture(noise_tex, p / vec2(900.0, 420.0) + vec2(clock * 0.012, 0.0)).r * 0.6
			+ texture(noise_tex, p / vec2(380.0, 170.0) - vec2(clock * 0.02, 0.0)).g * 0.4;
		float a = smoothstep(0.30, 0.68, m + (d - 0.5) * 0.04);
		a = floor(a * 6.0 + 0.5) / 6.0 * mist * (0.3 + 0.7 * ambient.g);
		vec3 mc = vec3(0.86, 0.90, 0.93) * ambient;
		float out_a = a + c.a * (1.0 - a);
		c.rgb = (mc * a + c.rgb * c.a * (1.0 - a)) / max(out_a, 0.001);
		c.a = out_a;
	}
	if (hidden > 0.0) {
		vec3 dark = parchment(p) * (0.72 + 0.28 * ambient);
		// A darker rim where the unknown meets the known.
		dark = mix(dark, INK, (1.0 - hidden) * 0.6);
		c = vec4(mix(c.rgb, dark, hidden), max(c.a, hidden));
	}
	if (flash > 0.0) {
		c = vec4(mix(c.rgb, vec3(0.93, 0.95, 1.0), flash), max(c.a, flash * 0.6));
	}
	COLOR = c;
}
