#version 450
// texture * tint (premultiplication is not used: blend is SRC_ALPHA / ONE_MINUS_SRC_ALPHA on straight-alpha art).
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_texture;
layout(push_constant) uniform Push { layout(offset = 32) vec4 tint; } pc;

void main()
{
	o_color = texture(u_texture, v_uv) * pc.tint;
}
