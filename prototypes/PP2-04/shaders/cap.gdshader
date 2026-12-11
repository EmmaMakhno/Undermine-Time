// Face of a cut level (§18.5): the solid cubes of one level, drawn flat at the top of that
// level, sharp, with the cell grid. One plane per level; scripts/views.gd shows the planes needed.
shader_type spatial;
render_mode unshaded, cull_back;

#include "res://shaders/common.gdshaderinc"

uniform int layer = 0;   // level index of this plane

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = vec3(0.0, 1.0, 0.0);
}

void fragment() {
	ivec2 c = ivec2(floor(wpos.xz));
	// cube_tex holds what the player knows (§10.6): the material as last seen. A black cube
	// keeps the solid material it had before it became unknown, so it is drawn as a plain
	// dark fill whether it is open or solid now (§18.5). Above the drawn top of a column
	// (a black surface column is drawn up to level 0) the cube is drawn as air.
	int code = cube_code(ivec3(c, layer));
	int mat = code & 7;
	if (mat == MAT_OPEN || mat == MAT_DUG || layer > column_top(c)) {
		discard;
	}
	int st = show_all ? 2 : ((code >> 3) & 3);
	// A cube under the column's top that has only ever been seen from the surface is still
	// black; the top cube of a column shows the surface cell's state.
	if (layer == column_top(c) && !show_all) {
		st = int(column_at(c).a);
	}
	vec2 f = fract(wpos.xz);
	vec2 d = min(f, 1.0 - f);
	float grid = min(d.x, d.y) < 0.03 ? 0.6 : 1.0;
	vec3 col;
	if (st == 0) {
		col = vec3(0.035) * (grid < 1.0 ? 2.0 : 1.0);
	} else {
		float g = level_grey(layer) * material_pattern(mat, wpos.xz) * grid;
		if (st == 1) {
			g *= fog_dim;
		}
		col = vec3(clamp(g, 0.0, 1.0));
	}
	ALBEDO = col;
}
