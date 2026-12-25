// Full-screen retro grade: ordered dither + color quantization, chromatic aberration,
// scanlines, grain, vignette and a "fear" / "glitch" channel driven by gameplay.
shader_type canvas_item;
render_mode unshaded;

uniform sampler2D screen_tex : hint_screen_texture, filter_nearest, repeat_disable;
uniform float levels = 20.0;
uniform float dither_amt = 1.0;
uniform float grain = 0.05;
uniform float aberr = 1.2;
uniform float scan = 0.10;
uniform float vignette = 0.55;
uniform float fear = 0.0;
uniform float glitch = 0.0;

const float BAYER[16] = float[16](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void fragment() {
	vec2 uv = SCREEN_UV;
	float tick = floor(TIME * 12.0);
	float band = floor(uv.y * 24.0);
	float jitter = (hash(vec2(band, tick)) - 0.5) * step(0.6, hash(vec2(band, tick + 3.0)));
	uv.x += jitter * glitch * 0.1;

	vec2 d = (uv - 0.5) * aberr * SCREEN_PIXEL_SIZE * 2.0 * (1.0 + fear * 2.0 + glitch * 5.0);
	vec3 c = vec3(texture(screen_tex, uv + d).r, texture(screen_tex, uv).g, texture(screen_tex, uv - d).b);

	ivec2 ip = ivec2(FRAGCOORD.xy);
	float b = BAYER[(ip.y & 3) * 4 + (ip.x & 3)] / 16.0 - 0.5;
	c = floor(c * levels + 0.5 + b * dither_amt) / levels;

	c *= 1.0 - scan * step(0.5, fract(FRAGCOORD.y * 0.5));
	c += (hash(FRAGCOORD.xy + floor(TIME * 24.0)) - 0.5) * grain;

	float v = smoothstep(0.9, 0.25, length(uv - 0.5) * (1.0 + fear * 0.7));
	c *= mix(1.0 - vignette, 1.0, v);

	float flash = step(0.88, hash(vec2(floor(TIME * 20.0), 7.0))) * glitch;
	c = mix(c, vec3(1.0) - c, flash);
	COLOR = vec4(c, 1.0);
}
