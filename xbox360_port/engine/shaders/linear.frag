#version 450
// Linear gradient; p = (ramp row, spread 0 pad 1 reflect 2 repeat, focal point, 0). The ramp holds 256 straight-alpha stops a row.
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_ramp;
layout(push_constant) uniform Push { vec4 x; vec4 y; vec4 mul; vec4 add; vec4 gx; vec4 gy; vec4 p; } pc;

void main()
{
	float t = v_uv.x;
	float pad = clamp(t, 0.0, 1.0);
	float repeated = fract(t);
	float reflected = 1.0 - abs(fract(t * 0.5) * 2.0 - 1.0);
	float s = pc.p.y < 0.5 ? pad : (pc.p.y < 1.5 ? reflected : repeated);
	vec4 c = textureLod(u_ramp, vec2((s * 255.0 + 0.5) / 256.0, pc.p.x), 0.0);
	c = clamp(c * pc.mul + pc.add, vec4(0.0), vec4(1.0));
	o_color = vec4(c.rgb * c.a, c.a);
}
