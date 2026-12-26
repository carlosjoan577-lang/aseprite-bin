#version 450
// Glow and drop shadow: u_blur is the blurred layer. color is straight; k = (strength, inner, knockout, 0), offset in uv.
layout(location = 0) in vec2 v_uv;
layout(location = 0) out vec4 o_color;
layout(set = 0, binding = 0) uniform sampler2D u_layer;
layout(set = 1, binding = 0) uniform sampler2D u_blur;
layout(push_constant) uniform Push { vec4 x; vec4 y; vec4 color; vec4 k; vec4 gx; vec4 gy; vec4 offset; } pc;

void main()
{
	vec4 own = textureLod(u_layer, v_uv, 0.0);
	float a = textureLod(u_blur, v_uv - pc.offset.xy, 0.0).a;
	float outer = clamp(a * pc.k.x, 0.0, 1.0) * pc.color.a;
	float inner = clamp((1.0 - a) * pc.k.x, 0.0, 1.0) * pc.color.a * own.a;
	float g = mix(outer, inner, pc.k.y);
	vec4 glow = vec4(pc.color.rgb * g, g);
	vec4 over_out = own + glow * (1.0 - own.a);
	vec4 over_in = vec4(glow.rgb + own.rgb * (1.0 - g / max(own.a, 0.001)), own.a);
	vec4 cut_out = glow * (1.0 - own.a);
	vec4 kept = mix(over_out, over_in, pc.k.y);
	vec4 cut = mix(cut_out, glow, pc.k.y);
	o_color = mix(kept, cut, pc.k.z);
}
