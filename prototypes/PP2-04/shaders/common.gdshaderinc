// Shared by the shaders of the prototype PP2-04. GDD §18.4 (ground greyscale by elevation,
// materials by surface pattern), §18.5 (see-through ground, level views), §10.6 (map states).

// One byte per cube: material in bits 0-2, map state in bits 3-4 (see scripts/world.gd).
uniform sampler2DArray cube_tex : filter_nearest, repeat_disable;
// One texel per column: r see-through class, g top level index, b surface condition, a surface map state.
uniform sampler2D column_tex : filter_nearest, repeat_disable;

uniform float level_h = 0.618;     // terrain.level.height_fraction
uniform int level_min = -7;        // terrain.level.min
uniform int level_count = 15;      // terrain.level.count
uniform int map_n = 512;

// View state, set by scripts/views.gd.
uniform int view_mode = 0;          // 0 surface view, 1 level view with one cut, 2 several levels, 3 all levels
uniform int cut_style = 0;          // view_mode 1: 0 cut with faded depth, 1 cut level only
uniform float cut_top = 1000.0;     // y of the top of the cut level
uniform float cut_bottom = -1000.0; // y of the bottom of the cut level
uniform int level_mask = 0;         // view_mode 2: bit per level index shown
uniform int see_mode = 0;           // see-through ground: 0 graded, 1 in sight only, 2 off
uniform bool show_all = false;      // prototype key M: ignore the map states
uniform float alpha_visible = 0.3;
uniform float alpha_fog = 0.62;
uniform float fade_per_level = 0.16;
uniform float fade_max = 0.85;
uniform float fog_dim = 0.55;
uniform float fog_surface_dim = 0.78;
uniform vec3 sun_dir = vec3(0.45, 0.8, 0.3);

varying vec3 wpos;
varying vec3 wnrm;

const int MAT_OPEN = 0;
const int MAT_SOIL = 1;
const int MAT_STONE = 2;
const int MAT_ORE = 3;
const int MAT_CRYSTAL = 4;
const int MAT_RUBBLE = 5;
const int MAT_DUG = 6;

// (x, z, level index) of the cube that holds point p.
ivec3 cube_at(vec3 p) {
	return ivec3(int(floor(p.x)), int(floor(p.z)), int(floor(p.y / level_h)) - level_min);
}

bool in_map(ivec2 c) {
	return c.x >= 0 && c.y >= 0 && c.x < map_n && c.y < map_n;
}

int cube_code(ivec3 c) {
	if (!in_map(c.xy) || c.z >= level_count) {
		return 0;
	}
	if (c.z < 0) {
		return MAT_STONE;
	}
	return int(texelFetch(cube_tex, ivec3(c.x, c.y, c.z), 0).r * 255.0 + 0.5);
}

vec4 column_at(ivec2 c) {
	ivec2 cc = clamp(c, ivec2(0), ivec2(map_n - 1));
	return texelFetch(column_tex, cc, 0) * 255.0 + 0.5;
}

int column_top(ivec2 c) {
	int t = int(column_at(c).g);
	return t == 255 ? -1 : t;
}

// True if point q lies in the open space above the top of its column (the air over the ground).
bool sky_open(vec3 q) {
	ivec3 c = cube_at(q);
	return in_map(c.xy) && c.z > column_top(c.xy);
}

// A face of the ground surface: the air over the ground lies in front of it or just above it.
// Faces of tunnels and chambers have solid ground between them and that air.
bool ground_surface(vec3 p, vec3 n) {
	return sky_open(p + n * vec3(0.3, 0.3 * level_h, 0.3))
		|| sky_open(p + n * vec3(0.6, 0.6 * level_h, 0.6))
		|| sky_open(p + vec3(0.0, 0.75 * level_h, 0.0));
}

// §18.4: darkest grey at the lowest level, lightest at the highest, 15 even steps, neither pure.
float level_grey(int level_index) {
	return 0.15 + 0.72 * float(clamp(level_index, 0, level_count - 1)) / float(level_count - 1);
}

float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1, 0)), u.x),
		mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), u.x), u.y);
}

// World coordinates of a face, in cell widths, on the plane the face mostly lies in.
vec2 face_uv(vec3 p, vec3 n) {
	vec3 a = abs(n);
	if (a.y >= a.x && a.y >= a.z) {
		return p.xz;
	}
	if (a.x >= a.z) {
		return vec2(p.z, p.y);
	}
	return vec2(p.x, p.y);
}

// §18.4: each material has its own surface pattern; hue is not used. Returns a brightness factor.
float material_pattern(int m, vec2 uv) {
	if (m == MAT_STONE) {
		vec2 q = uv * vec2(2.0, 3.0);
		q.x += 0.5 * mod(floor(q.y), 2.0);
		vec2 f = fract(q);
		float joint = step(f.x, 0.07) + step(f.y, 0.1);
		return joint > 0.0 ? 0.62 : 1.05 + 0.06 * (hash12(floor(q)) - 0.5);
	}
	if (m == MAT_ORE) {
		vec2 q = uv * 4.0;
		vec2 cell = floor(q);
		vec2 f = fract(q) - 0.5 - (vec2(hash12(cell), hash12(cell + 7.0)) - 0.5) * 0.4;
		float d = length(f);
		float base = 0.9 + 0.08 * hash12(floor(uv * 10.0));
		return d < 0.17 ? 0.32 : (d < 0.22 ? 1.25 : base);
	}
	if (m == MAT_CRYSTAL) {
		vec2 q = vec2(uv.x + uv.y, uv.x - uv.y) * 2.2;
		vec2 f = abs(fract(q) - 0.5);
		float d = f.x + f.y;
		return d < 0.22 ? 1.4 : (d > 0.42 ? 0.7 : 1.0);
	}
	if (m == MAT_RUBBLE) {
		vec2 q = uv * 3.0;
		vec2 f = fract(q);
		float r = hash12(floor(q));
		float gap = step(f.x, 0.12 + 0.1 * r) + step(f.y, 0.12 + 0.1 * hash12(floor(q) + 3.0));
		return gap > 0.0 ? 0.6 : 0.8 + 0.35 * r;
	}
	// Soil: a fine grain.
	return 0.94 + 0.12 * (hash12(floor(uv * 9.0)) - 0.5);
}

// Excavated ground (§18.4): faces of dug space carry diagonal hatching over their material.
float excavated_pattern(vec2 uv) {
	return fract((uv.x + uv.y) * 4.0) < 0.2 ? 0.78 : 1.0;
}

// Surface conditions (§18.4): fertile farmland, depleted farmland, mud.
float condition_pattern(int cond, vec2 uv) {
	if (cond == 1) {
		float f = fract(uv.y * 2.0);
		return 0.78 + 0.3 * smoothstep(0.25, 0.45, f) * (1.0 - smoothstep(0.65, 0.85, f));
	}
	if (cond == 2) {
		float f = fract(uv.y * 2.0);
		float furrow = smoothstep(0.25, 0.45, f) * (1.0 - smoothstep(0.65, 0.85, f));
		float broken = step(0.45, hash12(floor(uv * vec2(1.5, 2.0))));
		return 1.02 + 0.12 * furrow * broken - 0.05 * (1.0 - broken);
	}
	if (cond == 3) {
		return 0.55 + 0.22 * vnoise(uv * 1.7);
	}
	return 1.0;
}

// Restrained cel shading (§18.1): two tones with a short soft step.
float cel(vec3 n) {
	float lam = dot(normalize(n), normalize(sun_dir));
	return mix(0.66, 1.0, smoothstep(0.12, 0.3, lam)) + 0.05 * n.y;
}

float bayer4(vec2 frag) {
	ivec2 q = ivec2(mod(frag, 4.0));
	int i = q.x + q.y * 4;
	int m[16] = int[16](0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
	return (float(m[i]) + 0.5) / 16.0;
}

// Level views (§18.5). open_level: level index of the open side of the fragment;
// sky: the fragment faces the open space above its column's top (the ground surface).
bool kept_by_view(float y, int open_level, bool sky) {
	if (view_mode == 1) {
		if (y > cut_top + 0.002) {
			return false;
		}
		if (cut_style == 1 && y < cut_bottom - 0.02) {
			return false;
		}
	} else if (view_mode == 2) {
		if (y > cut_top + 0.002) {
			return false;
		}
		int l = clamp(open_level, 0, level_count - 1);
		if (((level_mask >> l) & 1) == 0) {
			return false;
		}
	} else if (view_mode == 3) {
		if (sky) {
			return false;
		}
	}
	return true;
}

// §18.5 cut with faded depth: the levels below the cut are faded, deeper ones darker.
vec3 depth_fade(vec3 col, float y) {
	if (view_mode == 1 && cut_style == 0) {
		float below = (cut_bottom - y) / level_h;
		if (below > 0.05) {
			float f = clamp(below * fade_per_level + 0.12, 0.0, fade_max);
			return mix(col, vec3(0.03, 0.03, 0.035), f);
		}
	}
	return col;
}

// §18.5: the cut level is drawn sharp, with the cell grid shown.
float grid_lines(vec3 p) {
	if (view_mode == 1 || view_mode == 2) {
		if (p.y >= cut_bottom - 0.03 && p.y <= cut_top + 0.03) {
			vec2 f = fract(p.xz);
			vec2 d = min(f, 1.0 - f);
			if (min(d.x, d.y) < 0.03) {
				return 0.6;
			}
		}
	}
	return 1.0;
}
