#version 450
// Gradients, bitmaps and textured quads: gx/gy take the vertex to paint space.
layout(location = 0) in vec2 a_position;
layout(location = 1) in vec4 a_color;
layout(location = 0) out vec2 v_uv;
layout(push_constant) uniform Push { vec4 x; vec4 y; vec4 mul; vec4 add; vec4 gx; vec4 gy; vec4 p; } pc;

void main()
{
	vec3 q = vec3(a_position, 1.0);
	gl_Position = vec4(dot(q, pc.x.xyz), dot(q, pc.y.xyz), 0.0, 1.0);
	v_uv = vec2(dot(q, pc.gx.xyz), dot(q, pc.gy.xyz));
}
