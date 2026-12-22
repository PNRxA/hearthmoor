shader_type canvas_item;
render_mode unshaded, blend_disabled;
// The whole ground in one quad: dual-grid terrain, water, roads, borders, overlays and grid,
// all worked out per art pixel from one small texture with a texel per tile.

#include "world.gdshaderinc"

const int LAYERS = 11;
const int LAND = 2;
const int MOUNTAIN = 10;

// r = terrain (255 unknown), g = road mask | border mask << 4, b = owner banner + 1, a = flags
uniform sampler2D tiles : filter_nearest, repeat_disable;
uniform sampler2D overlay : filter_nearest, repeat_disable;
uniform sampler2D sheet : filter_nearest, repeat_disable;
// xy = origin in the sheet, z = frames, w = 1 wide sheet, 2 own winter art (summed)
uniform vec4 ground_was[LAYERS];
uniform vec4 ground_now[LAYERS];
// How far the season has turned from `ground_was` to `ground_now`.
uniform float turn = 1.0;
uniform vec4 terrain_full[LAYERS];
uniform vec4 shore = vec4(0.0);
uniform vec2 road_row;
uniform vec2 bridge_row;
uniform vec2 border_row;
uniform float overlay_alpha = 0.0;
uniform float owner_fill = 0.0;
uniform float grid = 0.0;
uniform vec4 ring = vec4(0.0); // centre and radius in art pixels, w = strength
uniform vec4 ring_color = vec4(0.984, 0.875, 0.42, 1.0);

const int ROAD = 1;
const int BRIDGE = 2;

varying vec2 world;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

ivec4 tile_at(ivec2 t) {
	return ivec4(texelFetch(tiles, clamp(t, ivec2(0), ivec2(map_px / 16.0) - 1), 0) * 255.0 + 0.5);
}

uint scramble(ivec2 p) {
	uint h = uint(p.x) * 0x9E3779B1u ^ uint(p.y) * 0x85EBCA77u;
	h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
	return h ^ (h >> 13u);
}

int step_of(float frames) {
	return int(mod(clock * 3.2, max(frames, 1.0)));
}

vec4 layer(vec4 s, vec4 full, int mask, ivec2 local, ivec2 cell) {
	ivec2 at = ivec2((mask & 3) * 16, (mask >> 2) * 16) + local;
	if ((int(s.w) & 1) != 0) {
		return texelFetch(sheet, ivec2(s.xy) + (cell & ivec2(3)) * 64 + at + ivec2(step_of(s.z) * 256, 0), 0);
	}
	if (mask == 15 && full.z > 0.0) {
		uint h = scramble(cell) % 16u;
		int v = h < 9u ? 0 : (h < 12u ? 1 : (h < 14u ? 2 : 3));
		return texelFetch(sheet, ivec2(full.xy) + ivec2(v * 16, step_of(full.z) * 16) + local, 0);
	}
	return texelFetch(sheet, ivec2(s.xy) + at + ivec2(step_of(s.z) * 64, 0), 0);
}

int mask_from(ivec4 t, int least) {
	return (t.x >= least ? 1 : 0) | (t.y >= least ? 2 : 0) | (t.z >= least ? 4 : 0) | (t.w >= least ? 8 : 0);
}

// For ground without winter art: drifts gather from noise, then fill in.
vec3 snowed(vec3 c, vec2 p, int terrain) {
	float n = texture(noise_tex, p / 230.0).r * 0.6 + texture(noise_tex, p / 47.0).g * 0.4;
	float cover = smoothstep(0.0, 0.16, snow * 1.1 - n + (bayer(p) - 0.5) * 0.1);
	if (cover < 0.5) {
		return c;
	}
	float g = dot(c, vec3(0.3, 0.59, 0.11));
	vec3 s = g > 0.62 ? vec3(1.0) : (g > 0.5 ? vec3(0.933, 0.965, 0.969) : (g > 0.36 ? vec3(0.847, 0.902, 0.933) : vec3(0.725, 0.804, 0.878)));
	return mix(c, s, terrain == MOUNTAIN ? 0.45 : 0.85);
}

void fragment() {
	vec2 p = floor(world);
	ivec2 ip = ivec2(p);
	ivec2 q = ip - 8;
	ivec2 cell = ivec2(floor(vec2(q) / 16.0));
	ivec2 local = q - cell * 16;
	ivec4 nw = tile_at(cell);
	ivec4 ne = tile_at(cell + ivec2(1, 0));
	ivec4 sw = tile_at(cell + ivec2(0, 1));
	ivec4 se = tile_at(cell + ivec2(1, 1));
	ivec4 k = ivec4(nw.r, ne.r, sw.r, se.r);
	int paved = int((nw.a & 3) == ROAD) + int((ne.a & 3) == ROAD) + int((sw.a & 3) == ROAD) + int((se.a & 3) == ROAD);

	// Corners not seen yet borrow a neighbour's ground; fog hides them anyway.
	int known = k.x < LAYERS ? k.x : (k.y < LAYERS ? k.y : (k.z < LAYERS ? k.z : (k.w < LAYERS ? k.w : 5)));
	k = ivec4(k.x < LAYERS ? k.x : known, k.y < LAYERS ? k.y : known, k.z < LAYERS ? k.z : known, k.w < LAYERS ? k.w : known);

	// Seasons creep across the land in patches.
	bool turned = true;
	if (turn < 1.0) {
		float patchy = texture(noise_tex, p / 330.0).r * 0.7 + texture(noise_tex, p / 60.0).g * 0.3;
		turned = clamp((patchy - 0.25) * 2.0, 0.0, 0.99) + (bayer(p) - 0.5) * 0.08 < turn * 1.1;
	}

	int low = min(min(k.x, k.y), min(k.z, k.w));
	int high = max(max(k.x, k.y), max(k.z, k.w));
	int top = low;
	bool foam = false;
	vec4 sheet_of = turned ? ground_now[low] : ground_was[low];
	vec3 c = layer(sheet_of, terrain_full[low], 15, local, cell).rgb;
	for (int t = low + 1; t <= high; t++) {
		if (k.x != t && k.y != t && k.z != t && k.w != t) {
			continue;
		}
		if (t >= LAND && low < LAND && !foam) {
			foam = true;
			if (shore.z > 0.0) {
				vec4 s = layer(shore, vec4(0.0), mask_from(k, LAND), local, cell);
				c = mix(c, s.rgb, s.a);
			}
		}
		vec4 so = turned ? ground_now[t] : ground_was[t];
		vec4 s = layer(so, terrain_full[t], mask_from(k, t), local, cell);
		c = mix(c, s.rgb, s.a);
		if (s.a > 0.9) {
			top = t;
			sheet_of = so;
		}
	}

	if (top < LAND) {
		if (!foam) {
			// Slow glints on open water.
			float g = texture(noise_tex, p / vec2(170.0, 60.0) + vec2(clock * 0.012, clock * 0.02)).r
				* texture(noise_tex, p / vec2(110.0, 38.0) - vec2(clock * 0.017, 0.0)).g;
			if (g > 0.40 && (ip.y & 1) == 0) {
				c = mix(c, vec3(0.651, 0.878, 0.863), top == 0 ? 0.25 : 0.45);
			}
		}
	} else {
		// Large soft patches keep wide plains from looking tiled.
		float n = texture(noise_tex, p / 700.0).g + (bayer(p) - 0.5) * 0.05;
		c *= n > 0.58 ? vec3(1.045, 1.035, 0.98) : (n < 0.42 ? vec3(0.94, 0.965, 0.99) : vec3(1.0));
		if (snow > 0.0 && int(sheet_of.w) < 2 && top != 8) {
			c = snowed(c, p, top);
		}
	}

	ivec2 tile = ivec2(floor(p / 16.0));
	ivec2 in_tile = ip - tile * 16;
	ivec4 info = tile_at(tile);
	if ((info.a & ROAD) != 0) {
		vec2 row = (info.a & BRIDGE) != 0 ? bridge_row : road_row;
		vec4 s = texelFetch(sheet, ivec2(row) + ivec2((info.g & 15) * 16, 0) + in_tile, 0);
		float n = texture(noise_tex, p / 61.0).g;
		if (s.a > 0.9 && snow > 0.0 && n + bayer(p) * 0.25 < snow * 0.62) {
			s.rgb = mix(s.rgb, vec3(0.847, 0.902, 0.933), 0.8);
		}
		c = mix(c, s.rgb, s.a);
	}
	if (paved == 4) {
		// Road masks know no diagonals: pave the hole where four road tiles meet.
		ivec2 o = local - 8;
		if (max(abs(o.x), abs(o.y)) < 6) {
			vec4 s = texelFetch(sheet, ivec2(road_row) + ivec2(240, 0) + local, 0);
			c = mix(c, s.rgb, s.a);
		}
	}

	if (owner_fill > 0.0 && info.b > 0) {
		vec3 o = texelFetch(banners, ivec2(2, info.b), 0).rgb;
		float stripe = float(((ip.x + ip.y) & 7) < 4);
		c = mix(c, o, owner_fill * (0.42 + 0.14 * stripe));
	}
	if (overlay_alpha > 0.0) {
		vec4 o = texelFetch(overlay, clamp(tile, ivec2(0), ivec2(map_px / 16.0) - 1), 0);
		bool rim = in_tile.x == 0 || in_tile.y == 0;
		c = mix(c, o.rgb, o.a * overlay_alpha * (rim ? 0.35 : 1.0));
	}
	if (grid > 0.0 && (in_tile.x == 0 || in_tile.y == 0) && ((ip.x + ip.y) & 1) == 0) {
		c = mix(c, vec3(0.12, 0.10, 0.18), grid);
	}
	c = grade(c, p);

	if (info.b > 0 && (info.g >> 4) != 0) {
		vec4 s = texelFetch(sheet, ivec2(border_row) + ivec2((info.g >> 4) * 16, 0) + in_tile, 0);
		c = mix(c, banner(s.rgb, info.b), 0.9 * s.a);
	}
	if (ring.w > 0.0) {
		vec2 off = p + 0.5 - ring.xy;
		float d = length(off);
		if (d < ring.z) {
			c = mix(c, ring_color.rgb, 0.10 * ring.w);
		}
		float dash = fract((atan(off.y, off.x) * ring.z) / 12.0 + clock * 0.5);
		if (abs(d - ring.z) < 1.0 && dash < 0.62) {
			c = mix(c, ring_color.rgb, 0.95 * ring.w);
		} else if (abs(d - ring.z - 1.0) < 1.0 && dash < 0.62) {
			c = mix(c, vec3(0.12, 0.10, 0.18), 0.5 * ring.w);
		}
	}
	COLOR = vec4(c, 1.0);
}
