#version 450
// Unit quad (0..1) -> clip space rect, with a texture window. place = (x, y, w, h) in clip space, uv = (u0, v0, du, dv).
layout(location = 0) in vec4 a_position;
layout(location = 0) out vec2 v_uv;
layout(push_constant) uniform Push { vec4 place; vec4 uv; } pc;

void main()
{
	gl_Position = vec4(pc.place.xy + a_position.xy * pc.place.zw, 0.0, 1.0);
	v_uv = pc.uv.xy + a_position.xy * pc.uv.zw;
}
