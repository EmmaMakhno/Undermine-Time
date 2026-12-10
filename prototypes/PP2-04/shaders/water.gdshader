// Clear water (§18.4): the grey ground beneath shows through; the water shows by surface
// shine, ripples and flow (§18.6). Transparent, drawn after the opaque ground.
shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, blend_mix;

#include "res://shaders/common.gdshaderinc"

varying vec3 flowv;

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	flowv = vec3(COLOR.r * 2.0 - 1.0, COLOR.g * 2.0 - 1.0, COLOR.b);
}

void fragment() {
	vec3 n = normalize(wnrm);
	ivec3 wc = cube_at(wpos - n * vec3(0.05, 0.05 * level_h, 0.05));
	bool surface_water = wc.z > column_top(wc.xy);
	if (!kept_by_view(wpos.y, wc.z, surface_water)) {
		discard;
	}
	int st = surface_water ? int(column_at(wc.xy).a) : ((cube_code(wc) >> 3) & 3);
	if (show_all) {
		st = 2;
	}
	if (st == 0) {
		discard;
	}
	vec2 fl = flowv.xy;
	float speed = flowv.z;
	vec2 uv = wpos.xz + (n.y > 0.5 ? vec2(0.0) : vec2(wpos.y));
	vec2 moved = uv - fl * TIME * 1.6;
	float r = 0.5 * sin(moved.x * 2.7 + TIME * 1.1 + 1.3 * sin(moved.y * 1.9))
		+ 0.5 * sin(moved.y * 3.3 - TIME * 0.9 + 1.1 * sin(moved.x * 1.4));
	float crest = smoothstep(0.55, 0.95, r);
	// Flow streaks: thin lines across the flow direction that travel with it.
	float along = dot(wpos.xz, normalize(fl + vec2(0.0001))) - TIME * 1.6;
	float streak = speed * smoothstep(0.8, 0.97, fract(along * 0.9 + 0.3 * vnoise(wpos.xz * 1.3)));
	vec3 V = normalize(CAMERA_POSITION_WORLD - wpos);
	float fres = pow(1.0 - clamp(abs(dot(V, n)), 0.0, 1.0), 3.0);
	float shine = pow(clamp(dot(reflect(-normalize(sun_dir), n + vec3(r * 0.15, 0.0, r * 0.1)), V), 0.0, 1.0), 40.0);
	vec3 col = mix(vec3(0.78, 0.9, 0.97), vec3(1.0), clamp(crest * 0.6 + streak + shine, 0.0, 1.0));
	float a = 0.1 + 0.4 * fres + 0.18 * crest + 0.45 * streak + 0.6 * shine;
	if (st == 1) {
		a *= 0.6;
	}
	ALBEDO = depth_fade(col, wpos.y);
	ALPHA = clamp(a, 0.0, 0.9);
}
