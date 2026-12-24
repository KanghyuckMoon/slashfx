shader_type spatial;
render_mode unshaded, blend_premul_alpha, depth_draw_never, cull_disabled, shadows_disabled;

uniform sampler2D sheet : source_color, filter_linear;
uniform ivec2 grid = ivec2(8, 8);
uniform int frame = 0;
uniform float brightness = 1.0;
// metres by which the picture is moved towards the camera for the depth test only, so the floor does not cut it
uniform float pull = 5.0;

void vertex() {
	// face the camera
	MODELVIEW_MATRIX = VIEW_MATRIX * mat4(
		INV_VIEW_MATRIX[0] * length(MODEL_MATRIX[0]),
		INV_VIEW_MATRIX[1] * length(MODEL_MATRIX[1]),
		INV_VIEW_MATRIX[2] * length(MODEL_MATRIX[2]),
		MODEL_MATRIX[3]);
	vec3 at = (MODELVIEW_MATRIX * vec4(VERTEX, 1.0)).xyz;
	POSITION = PROJECTION_MATRIX * vec4(at, 1.0);
	float far = length(at);
	vec4 near = PROJECTION_MATRIX * vec4(at * max(1.0 - pull / far, 0.1), 1.0);
	POSITION.z = near.z / near.w * POSITION.w;
}

void fragment() {
	vec4 c = textureLod(sheet, (UV + vec2(float(frame % grid.x), float(frame / grid.x))) / vec2(grid), 0.0);
	ALBEDO = c.rgb * brightness;
	ALPHA = c.a;
}
