// Units and structures. Cut by level views like the ground (§18.5). In a level view with
// faded depth, surface units and buildings show as outlines (mode 1).
shader_type spatial;
render_mode unshaded, cull_disabled;

#include "res://shaders/common.gdshaderinc"

uniform vec3 base_color : source_color = vec3(0.7);
uniform int mode = 0;               // 0 solid, 1 outline
uniform bool box = true;            // a box: outlines along its edges; otherwise along its rim
uniform vec3 half_size = vec3(0.5);
uniform bool clip_by_cut = true;

varying vec3 lpos;

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	lpos = VERTEX;
}

void fragment() {
	if (clip_by_cut && (view_mode == 1 || view_mode == 2) && wpos.y > cut_top + 0.002) {
		discard;
	}
	vec3 n = normalize(wnrm);
	if (!FRONT_FACING) {
		n = -n;
	}
	vec3 V = normalize(CAMERA_POSITION_WORLD - wpos);
	float edge;
	if (box) {
		vec3 d = half_size - abs(lpos);
		float w = 0.08;
		edge = float(int(d.x < w) + int(d.y < w) + int(d.z < w) >= 2);
	} else {
		edge = float(abs(dot(V, n)) < 0.35);
	}
	if (mode == 1) {
		if (edge < 0.5) {
			discard;
		}
		ALBEDO = mix(base_color, vec3(1.0), 0.35);
	} else {
		vec3 c = base_color * cel(n);
		if (!FRONT_FACING) {
			c *= 0.45;   // inside of a cut structure
		}
		ALBEDO = mix(c, vec3(0.06), edge * 0.85);
	}
}
