#version 450
// One pass of a box blur along step. Each sample sits between two texels, so linear filtering reads both.
// k = (1 / width, weight of the last sample, its distance in texels, distance between samples); n = sample pairs before it.
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_layer;
layout(push_constant) uniform Push { vec4 x; vec4 y; vec4 k; vec4 unused; vec4 gx; vec4 gy; vec2 step; int n; } pc;

void main()
{
	vec4 sum = textureLod(u_layer, v_uv, 0.0);
	float d = 1.5;
	for (int i = 0; i < pc.n; i += 1)
	{
		vec2 o = pc.step * d;
		sum += (textureLod(u_layer, v_uv + o, 0.0) + textureLod(u_layer, v_uv - o, 0.0)) * 2.0;
		d += 2.0;
	}
	vec2 e = pc.step * pc.k.z;
	sum += (textureLod(u_layer, v_uv + e, 0.0) + textureLod(u_layer, v_uv - e, 0.0)) * pc.k.y;
	o_color = sum * pc.k.x;
}
