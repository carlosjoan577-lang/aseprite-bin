#version 450
// Copies a premultiplied layer.
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_layer;

void main()
{
	o_color = textureLod(u_layer, v_uv, 0.0);
}
