// Smoothed ground (§3.2) drawn greyscale by elevation with material patterns (§18.4),
// see-through ground and level views (§18.5), map states (§10.6).
shader_type spatial;
render_mode unshaded, cull_back, depth_draw_opaque;

#include "res://shaders/common.gdshaderinc"

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	vec3 n = normalize(wnrm);
	vec3 p = wpos;
	vec3 off = vec3(0.3, 0.3 * level_h, 0.3);
	ivec3 oc = cube_at(p + n * off);   // the open cube in front of the face
	ivec3 sc = cube_at(p - n * off);   // the solid cube behind the face
	bool sky = ground_surface(p, n);
	if (!kept_by_view(p.y, oc.z, sky)) {
		discard;
	}
	ivec2 here = ivec2(floor(p.xz));
	vec4 colt = column_at(here);

	// Map state (§10.6): the ground surface uses the state of its surface cell; every
	// other face uses the state of the cube behind it.
	int code = cube_code(sc);
	int st = sky ? int(colt.a) : ((code >> 3) & 3);
	if (show_all) {
		st = 2;
	}

	// See-through ground (§18.5): ordered dither, so the ground stays in the opaque pass.
	if (sky && view_mode == 0 && see_mode != 2 && st != 0) {
		int cls = int(colt.r);
		float a = 1.0;
		if (cls == 2) {
			a = alpha_visible;
		} else if (cls == 1 && see_mode == 0) {
			a = alpha_fog;
		}
		if (a < 1.0 && a <= bayer4(FRAGCOORD.xy)) {
			discard;
		}
	}

	vec3 col;
	if (st == 0) {
		col = vec3(0.035);   // black: a plain dark fill, the same for every material (§18.5)
	} else {
		vec2 uv = face_uv(p, n);
		int mat = code & 7;
		float g = level_grey(sc.z) * material_pattern(mat == 0 || mat == 6 ? 1 : mat, uv);
		if (sky) {
			g *= condition_pattern(int(colt.b), uv);
		}
		if ((cube_code(oc) & 7) == MAT_DUG) {
			g *= excavated_pattern(uv);
		}
		g *= cel(n);
		g *= grid_lines(p);
		if (st == 1) {
			g *= sky ? fog_surface_dim : fog_dim;
		}
		col = vec3(clamp(g, 0.0, 1.0));
	}
	ALBEDO = depth_fade(col, p.y);
}
