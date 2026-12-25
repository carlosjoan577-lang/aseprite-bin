// PSX-style spatial shader: vertex snapping, affine texture warp, nearest filtering,
// texture coordinates projected in meters (constant texel density on any box/cylinder).
// Lighting stays per-pixel (modern) on purpose; the post shader does the retro color work.
shader_type spatial;
render_mode cull_back, specular_disabled;

uniform sampler2D albedo_tex : source_color, filter_nearest, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
uniform float tex_per_meter = 0.5;
uniform float affine : hint_range(0.0, 1.0) = 0.8;
uniform float object_space : hint_range(0.0, 1.0) = 0.0;
uniform vec2 uv_offset = vec2(0.0);
uniform float snap_res = 120.0;
uniform vec4 emission_color : source_color = vec4(0.0, 0.0, 0.0, 1.0);
uniform float emission_energy = 0.0;

varying vec2 p_uv;
varying vec2 a_uv;
varying float a_w;

vec2 project_uv(vec3 p, vec3 n) {
	vec3 an = abs(n);
	if (an.y >= an.x && an.y >= an.z) {
		return vec2(p.x, p.z);
	}
	if (an.x >= an.z) {
		return vec2(p.z, -p.y);
	}
	return vec2(p.x, -p.y);
}

void vertex() {
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec3 wn = mat3(MODEL_MATRIX) * NORMAL;
	vec2 uv_world = project_uv(wp, wn);
	vec2 uv_obj = project_uv(VERTEX, NORMAL);
	p_uv = mix(uv_world, uv_obj, object_space) * tex_per_meter + uv_offset;

	vec4 clip = PROJECTION_MATRIX * (MODELVIEW_MATRIX * vec4(VERTEX, 1.0));
	if (clip.w > 0.05) {
		vec2 ndc = clip.xy / clip.w;
		ndc = floor(ndc * snap_res + 0.5) / snap_res;
		clip.xy = ndc * clip.w;
	}
	POSITION = clip;
	float w = max(clip.w, 0.05);
	a_uv = p_uv * w;
	a_w = w;
}

void fragment() {
	vec2 uv = mix(p_uv, a_uv / a_w, affine);
	vec4 t = texture(albedo_tex, uv);
	ALBEDO = t.rgb * tint.rgb;
	ROUGHNESS = 1.0;
	EMISSION = emission_color.rgb * emission_energy;
}
