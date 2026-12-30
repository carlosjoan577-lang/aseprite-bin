#version 450
// Colour matrix filter on straight colours; add in 0..1.
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_layer;
layout(push_constant) uniform Push { vec4 x; vec4 y; vec4 r; vec4 g; vec4 gx; vec4 gy; vec4 b; vec4 a; } pc;

void main()
{
	vec4 p = textureLod(u_layer, v_uv, 0.0);
	vec4 c = vec4(p.rgb / max(p.a, 0.001), p.a);
	vec4 add = vec4(pc.x.w, pc.y.w, pc.gx.w, pc.gy.w);
	vec4 o = clamp(vec4(dot(pc.r, c), dot(pc.g, c), dot(pc.b, c), dot(pc.a, c)) + add, vec4(0.0), vec4(1.0));
	float cover = p.a > 0.0 ? 1.0 : 0.0;
	o_color = vec4(o.rgb * o.a, o.a) * cover;
}
