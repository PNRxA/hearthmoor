// Shared by everything drawn in the world: light, weather tone and banner colours.
// "Art pixel" = one pixel of the source art, whatever the zoom.

uniform sampler2D light_map : filter_linear, repeat_disable;
uniform sampler2D noise_tex : filter_linear, repeat_enable;
uniform sampler2D banners : filter_nearest, repeat_disable;
uniform vec2 map_px = vec2(4096.0);
uniform vec3 ambient = vec3(1.0);
uniform vec3 lamp = vec3(1.0, 0.82, 0.55);
uniform float lamp_power = 0.0;
uniform float cloud_cover = 0.0;
uniform vec2 cloud_shift = vec2(0.0);
uniform float saturation = 1.0;
uniform float snow = 0.0;
uniform float clock = 0.0;
uniform float wind = 1.0;

// Ordered dither threshold, 0..1, on the art pixel grid.
float bayer(vec2 p) {
	ivec2 i = ivec2(p) & ivec2(3);
	int m = i.x ^ i.y;
	int v = ((m & 1) << 3) | ((i.y & 1) << 2) | (m & 2) | ((i.y & 2) >> 1);
	return (float(v) + 0.5) / 16.0;
}

// Light, cloud shadow and weather tone for a colour at world position `p` (art pixels).
vec3 grade(vec3 c, vec2 p) {
	p = floor(p) + 0.5;
	float d = bayer(p);
	vec3 a = ambient;
	if (cloud_cover > 0.0) {
		float n = texture(noise_tex, (p + cloud_shift) / 2600.0).r * 0.88 + texture(noise_tex, (p + cloud_shift * 1.15) / 900.0).g * 0.12;
		float s = smoothstep(0.52, 0.60, n + (d - 0.5) * 0.02);
		a *= mix(vec3(1.0), vec3(0.80, 0.83, 0.92), floor(s * 2.0 + 0.5) * 0.5 * cloud_cover);
	}
	if (lamp_power > 0.0) {
		float l = texture(light_map, p / map_px).r * (0.97 + 0.03 * sin(clock * 5.0 + p.x * 0.02));
		l = floor(l * 8.0 + 0.5 + (d - 0.5) * 0.7) / 8.0 * lamp_power;
		a = mix(a, max(a, lamp), clamp(l, 0.0, 1.0));
	}
	c *= a;
	float g = dot(c, vec3(0.3, 0.59, 0.11));
	return mix(vec3(g), c, saturation);
}

// Replaces the four team key colours by row `team` of the banner table.
vec3 banner(vec3 c, int team) {
	if (c.r > 0.25 && abs(c.r - c.b) < 0.01 && c.g < c.r * 0.45) {
		int shade = c.g > 0.2 ? 3 : (c.r > 0.7 ? 2 : (c.r > 0.45 ? 1 : 0));
		return texelFetch(banners, ivec2(shade, team), 0).rgb;
	}
	return c;
}
