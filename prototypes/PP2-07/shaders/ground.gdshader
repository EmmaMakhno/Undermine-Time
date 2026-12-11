// Ground of §18.4: greyscale lightness by elevation (vertex colour, from the cell's level)
// and the material shown by surface pattern rather than hue. UV2.x holds the material:
// 0 soil, 1 stone, 2 metal ore, 3 time crystal, 4 excavated ground, 5 rubble,
// 6 fertile farmland, 7 depleted farmland, 8 mud.
// Lighting in hard bands (restrained cel shading, §18.1).
shader_type spatial;
render_mode diffuse_toon, specular_disabled;

uniform float pattern_strength = 0.12;
uniform float grid_strength = 0.0;

varying vec3 world_pos;
varying float material_id;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	material_id = UV2.x;
}

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// distance to the nearest random point, for pebbles and blocks
float cells(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	float d = 8.0;
	for (int y = -1; y <= 1; y++) {
		for (int x = -1; x <= 1; x++) {
			vec2 o = vec2(float(x), float(y));
			vec2 r = o + vec2(hash(i + o), hash(i + o + 17.0)) - f;
			d = min(d, dot(r, r));
		}
	}
	return sqrt(d);
}

void fragment() {
	vec2 p = world_pos.xz;
	int id = int(material_id + 0.5);
	float k = 0.0;      // lightness change from the pattern
	float rough = 0.9;
	float spec = 0.2;
	if (id == 0) {        // soil: fine speckle
		k = (noise(p * 9.0) - 0.5) * 0.6 + (hash(floor(p * 14.0)) - 0.5) * 0.4;
	} else if (id == 1) { // stone: blocks with dark joints
		vec2 q = p * vec2(1.6, 2.4);
		q.x += floor(q.y) * 0.5;
		vec2 f = abs(fract(q) - 0.5);
		float joint = smoothstep(0.43, 0.48, max(f.x * 1.0, f.y * 1.0));
		k = -joint * 2.2 + (noise(p * 5.0) - 0.5) * 0.5;
		rough = 0.7;
	} else if (id == 2) { // metal ore: stone with bright flecks
		float c = cells(p * 3.0);
		k = (noise(p * 4.0) - 0.5) * 0.6 - 0.6;
		k += (1.0 - smoothstep(0.08, 0.16, c)) * 3.5;
		rough = 0.35;
		spec = 0.9;
	} else if (id == 3) { // time crystal: sharp facets of alternating lightness
		vec2 q = p * 1.5;
		vec2 f = fract(q) - 0.5;
		float facet = step(0.0, f.x * f.y) * 2.0 - 1.0;
		float diamond = step(abs(f.x) + abs(f.y), 0.32);
		k = facet * 1.2 + diamond * 2.4;
		rough = 0.15;
		spec = 1.0;
	} else if (id == 4) { // excavated ground: diagonal hatching
		float h = abs(fract((p.x + p.y) * 2.5) - 0.5);
		k = -smoothstep(0.32, 0.45, h) * 2.0 + (noise(p * 8.0) - 0.5) * 0.4;
	} else if (id == 5) { // rubble: pebbles of different lightness
		float c = cells(p * 2.6);
		float shade = hash(floor(p * 2.6));
		k = (smoothstep(0.25, 0.42, c)) * -2.0 + (shade - 0.5) * 1.6;
	} else if (id == 6) { // fertile farmland: deep regular furrows
		float f = abs(fract(p.x * 2.0) - 0.5);
		k = (smoothstep(0.1, 0.3, f) - 0.5) * 2.4 + (noise(p * 10.0) - 0.5) * 0.3;
	} else if (id == 7) { // depleted farmland: faint broken furrows
		float f = abs(fract(p.x * 2.0) - 0.5);
		float broken = step(0.45, noise(p * vec2(1.0, 2.5)));
		k = (smoothstep(0.1, 0.3, f) - 0.5) * 0.9 * broken + (noise(p * 12.0) - 0.5) * 0.7;
	} else if (id == 8) { // mud: smooth, wet, dark patches
		float n = noise(p * 1.7);
		k = -1.4 - smoothstep(0.45, 0.6, n) * 1.2;
		rough = 0.12;
		spec = 0.8;
	}
	vec3 base = COLOR.rgb;
	ALBEDO = clamp(base * (1.0 + k * pattern_strength), 0.0, 1.0);
	ROUGHNESS = rough;
	SPECULAR = spec;
	// thin cell grid
	vec2 g = abs(fract(p) - 0.5);
	ALBEDO *= 1.0 - grid_strength * smoothstep(0.47, 0.5, max(g.x, g.y));
}
