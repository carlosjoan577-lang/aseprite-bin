#version 450
// A layer used as a mask: only covered pixels reach the stencil.
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_layer;

void main()
{
	vec4 c = textureLod(u_layer, v_uv, 0.0);
	if (c.a < 0.002)
		discard;
	o_color = c;
}
