// Water of §18.4 and §18.6: crystal clear, so the grey ground beneath shows through; the
// water itself shows by surface shine, ripples and flow. flow_dir and flow_speed give the
// direction and speed of the visible flow (zero for standing water).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_disabled, specular_schlick_ggx;

uniform vec3 tint : source_color = vec3(0.92, 0.97, 1.0);
uniform float clarity = 0.82;
uniform vec2 flow_dir = vec2(0.0, 0.0);
uniform float flow_speed = 0.0;
uniform float ripple_scale = 3.0;
uniform float ripple_strength = 0.35;
uniform float streak_strength = 0.25;

varying vec3 world_pos;

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 p = world_pos.xz;
	vec2 drift = flow_dir * flow_speed * TIME;
	float t = TIME;
	// ripples: two moving noise layers give the surface normal
	float e = 0.05;
	vec2 q1 = p * ripple_scale - drift * ripple_scale + vec2(t * 0.15, t * 0.11);
	vec2 q2 = p * ripple_scale * 1.7 - drift * ripple_scale * 1.7 - vec2(t * 0.12, -t * 0.09);
	float h0 = noise(q1) + 0.5 * noise(q2);
	float hx = noise(q1 + vec2(e, 0.0)) + 0.5 * noise(q2 + vec2(e, 0.0));
	float hz = noise(q1 + vec2(0.0, e)) + 0.5 * noise(q2 + vec2(0.0, e));
	vec3 n = normalize(vec3(-(hx - h0) / e * ripple_strength * 0.1, 1.0, -(hz - h0) / e * ripple_strength * 0.1));
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	// flow streaks: light bands that move along the flow direction
	float streak = 0.0;
	if (flow_speed > 0.0) {
		vec2 side = vec2(-flow_dir.y, flow_dir.x);
		float along = dot(p, flow_dir) - flow_speed * t;
		float across = dot(p, side);
		streak = smoothstep(0.75, 1.0, noise(vec2(along * 1.2, across * 6.0)));
	}
	float fres = pow(1.0 - clamp(dot(normalize(VIEW), NORMAL), 0.0, 1.0), 4.0);
	ALBEDO = tint + streak * streak_strength;
	ALPHA = clamp((1.0 - clarity) + fres * 0.5 + streak * streak_strength, 0.0, 1.0);
	ROUGHNESS = 0.04;
	METALLIC = 0.0;
	SPECULAR = 0.9;
}
