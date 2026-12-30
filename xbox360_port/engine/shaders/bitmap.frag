#version 450
// Bitmap fill (straight alpha); p.x = 1 to repeat, uv in 0..1.
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_image;
layout(push_constant) uniform Push { vec4 x; vec4 y; vec4 mul; vec4 add; vec4 gx; vec4 gy; vec4 p; } pc;

void main()
{
	vec2 uv = mix(v_uv, fract(v_uv), pc.p.x);
	vec4 c = textureLod(u_image, uv, 0.0);
	c = clamp(c * pc.mul + pc.add, vec4(0.0), vec4(1.0));
	o_color = vec4(c.rgb * c.a, c.a);
}
