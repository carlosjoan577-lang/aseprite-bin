#version 450
// TextMeshPro/Distance Field, with everything constant over a run of glyphs worked out by ui::Menu (ui::TextStyle).
layout(location = 0) in vec4 v_color;
layout(location = 1) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_font;
layout(push_constant) uniform Style {
	vec4 face;
	vec4 edge;
	vec4 under;
	vec4 a;  // scale, bias, outline, softness
	vec4 b;  // outline alpha, underlay scale, underlay bias, underlay on
	vec4 c;  // underlay offset, alpha
} s;

void main()
{
	float d = (s.a.y - texture(u_font, v_uv).r) * s.a.x;
	float fill = 1.0 - clamp((d - s.a.z * 0.5 + s.a.w * 0.5) / (1.0 + s.a.w), 0.0, 1.0);
	float edge = clamp(d + s.a.z * 0.5, 0.0, 1.0) * s.b.x;
	vec4 o = mix(s.face, s.edge, edge) * fill;
	float below = clamp(texture(u_font, v_uv + s.c.xy).r * s.b.y - s.b.z, 0.0, 1.0);
	o += s.under * (below * (1.0 - o.a) * s.b.w);
	o_color = o * s.c.z * v_color;
}
