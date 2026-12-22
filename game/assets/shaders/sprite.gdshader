shader_type canvas_item;
render_mode unshaded;
// Every sprite in the world. One MultiMesh instance each, sampled from the single sheet.
// COLOR         = (sheet page + 16 * team, flags, tint index, alpha)
// INSTANCE_CUSTOM = (x, y within page, width, height) in texels

#include "world.gdshaderinc"

uniform sampler2D sheet : filter_nearest, repeat_disable;
uniform vec4 tints[24];

const int UNLIT = 1;
const int SWAY = 2;
const int OUTLINE = 4;
const int SOLID = 8;
const int FLASH = 16;
const int GHOST = 32;
const int SNOWCAP = 64;

varying flat ivec4 frame;
varying flat ivec4 look;
varying flat float alpha;
varying flat float phase;
varying vec2 texel;
varying vec2 world;

void vertex() {
	int packed = int(COLOR.r + 0.5);
	int flags = int(COLOR.g + 0.5);
	vec2 size = max(INSTANCE_CUSTOM.zw, vec2(1.0));
	frame = ivec4(INSTANCE_CUSTOM + 0.5);
	frame.y += (packed & 15) * 1024;
	look = ivec4(packed >> 4, flags, int(COLOR.b + 0.5), 0);
	alpha = COLOR.a;
	phase = MODEL_MATRIX[3].x * 0.011 + MODEL_MATRIX[3].y * 0.017;
	if ((flags & (SWAY | OUTLINE)) != 0) {
		VERTEX = VERTEX * (1.0 + 4.0 / size) - 2.0 / size;
	}
	texel = VERTEX * size;
	world = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

vec4 pick(ivec4 f, ivec2 t) {
	if (t.x < 0 || t.y < 0 || t.x >= f.z || t.y >= f.w) {
		return vec4(0.0);
	}
	return texelFetch(sheet, f.xy + t, 0);
}

void fragment() {
	int flags = look.y;
	ivec2 t = ivec2(floor(texel));
	if ((flags & SWAY) != 0) {
		// Shift whole rows by whole pixels, more towards the crown.
		float up = clamp(1.0 - (texel.y + 3.0) / float(frame.w), 0.0, 1.0);
		float gust = texture(noise_tex, world / 900.0 - vec2(clock * 0.035, 0.0)).r;
		float push = sin(clock * (1.1 + 0.5 * wind) + phase * 6.0) * 0.55 + (gust - 0.45) * 2.4;
		t.x -= int(round(push * wind * up * up * 1.35));
	}
	vec4 c = pick(frame, t);
	vec4 tint = tints[look.z];
	bool edge = false;
	if ((flags & OUTLINE) != 0 && c.a < 0.6) {
		float near = max(max(pick(frame, t + ivec2(1, 0)).a, pick(frame, t - ivec2(1, 0)).a), max(pick(frame, t + ivec2(0, 1)).a, pick(frame, t - ivec2(0, 1)).a));
		edge = near > 0.9;
	}
	if ((flags & SNOWCAP) != 0 && snow > 0.0 && c.a > 0.9) {
		float reach = snow * 5.4 - bayer(world) * 2.0;
		float open = 9.0;
		for (int i = 1; i <= 5; i++) {
			if (pick(frame, t - ivec2(0, i)).a < 0.6) {
				open = float(i);
				break;
			}
		}
		if (open < reach && t.y < frame.w - 8) {
			c.rgb = open < 3.0 ? vec3(1.0) : (open < 4.0 ? vec3(0.933, 0.965, 0.969) : vec3(0.847, 0.902, 0.933));
		}
	}
	if (c.a == 0.0 && !edge) {
		// Much of every frame is empty, and many lie on top of each other.
		discard;
	}
	c.rgb = banner(c.rgb, look.x);
	if ((flags & SOLID) != 0) {
		c = vec4(tint.rgb, c.a * tint.a);
	} else if ((flags & GHOST) != 0) {
		c.rgb = mix(c.rgb, tint.rgb, 0.45);
		c.a *= 0.82;
	} else if (look.z > 0 && (flags & OUTLINE) == 0) {
		c.rgb *= tint.rgb;
	}
	if ((flags & FLASH) != 0) {
		c.rgb = mix(c.rgb, vec3(1.0, 0.96, 0.9), 0.75);
	}
	if ((flags & UNLIT) == 0) {
		c.rgb = grade(c.rgb, world);
	}
	if (edge) {
		c = vec4(tint.rgb, 1.0);
	}
	c.a *= alpha;
	COLOR = c;
}
