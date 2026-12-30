#version 450
// Solid fills: one colour a vertex, tinted here; output is premultiplied. x/y = rows of the shape -> clip space matrix.
layout(location = 0) in vec2 a_position;
layout(location = 1) in vec4 a_color;
layout(location = 0) out vec4 v_color;
layout(push_constant) uniform Push { vec4 x; vec4 y; vec4 mul; vec4 add; vec4 gx; vec4 gy; vec4 p; } pc;

void main()
{
	vec3 q = vec3(a_position, 1.0);
	gl_Position = vec4(dot(q, pc.x.xyz), dot(q, pc.y.xyz), 0.0, 1.0);
	vec4 c = clamp(a_color * pc.mul + pc.add, vec4(0.0), vec4(1.0));
	v_color = vec4(c.rgb * c.a, c.a);
}
