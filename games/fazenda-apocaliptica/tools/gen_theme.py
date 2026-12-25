"""Writes resources/ui/theme.tres (project-wide theme: rusty farm-horror). Usage (from tools/): python3 gen_theme.py .."""
import sys
root = sys.argv[1]
subs = []


def box(sid, bg, border=None, bw=0, radius=2, margin=(10, 6, 10, 6), shadow=False):
    body = f'bg_color = Color({bg})\ncorner_radius_top_left = {radius}\ncorner_radius_top_right = {radius}\ncorner_radius_bottom_left = {radius}\ncorner_radius_bottom_right = {radius}\n'
    body += f'content_margin_left = {margin[0]}.0\ncontent_margin_top = {margin[1]}.0\ncontent_margin_right = {margin[2]}.0\ncontent_margin_bottom = {margin[3]}.0\n'
    if border:
        body += f'border_color = Color({border})\nborder_width_left = {bw}\nborder_width_top = {bw}\nborder_width_right = {bw}\nborder_width_bottom = {bw}\n'
    if shadow:
        body += 'shadow_color = Color(0, 0, 0, 0.5)\nshadow_size = 6\n'
    subs.append(f'[sub_resource type="StyleBoxFlat" id="{sid}"]\n{body}')


TEXT = "0.93, 0.87, 0.77, 1"
box("panel", "0.075, 0.065, 0.06, 0.94", "0.55, 0.32, 0.17, 1", 2, 3, (16, 14, 16, 14), True)
box("btn", "0.16, 0.12, 0.10, 1", "0.38, 0.24, 0.14, 1", 1)
box("btn_h", "0.26, 0.17, 0.11, 1", "0.9, 0.55, 0.3, 1", 1)
box("btn_p", "0.42, 0.24, 0.12, 1", "0.95, 0.65, 0.35, 1", 1)
box("btn_d", "0.10, 0.09, 0.09, 0.8", "0.2, 0.17, 0.15, 1", 1)
box("focus", "0, 0, 0, 0", "0.95, 0.7, 0.4, 1", 2)
box("slider", "0.05, 0.045, 0.04, 1", "0.3, 0.2, 0.12, 1", 1, 2, (0, 4, 0, 4))
box("slider_fill", "0.7, 0.42, 0.2, 1", None, 0, 2, (0, 4, 0, 4))
box("empty", "0, 0, 0, 0")
t = f'[gd_resource type="Theme" load_steps={len(subs) + 1} format=3]\n\n' + "\n".join(subs) + '\n[resource]\ndefault_font_size = 16\n'
t += f'Label/colors/font_color = Color({TEXT})\nLabel/colors/font_shadow_color = Color(0, 0, 0, 0.8)\nLabel/constants/shadow_offset_x = 1\nLabel/constants/shadow_offset_y = 1\n'
for typ in ("Button", "CheckBox"):
    t += f'{typ}/colors/font_color = Color({TEXT})\n{typ}/colors/font_hover_color = Color(1, 0.85, 0.6, 1)\n{typ}/colors/font_pressed_color = Color(1, 0.9, 0.7, 1)\n{typ}/colors/font_disabled_color = Color(0.5, 0.46, 0.42, 1)\n{typ}/colors/font_focus_color = Color(1, 0.9, 0.7, 1)\n'
t += 'Button/styles/normal = SubResource("btn")\nButton/styles/hover = SubResource("btn_h")\nButton/styles/pressed = SubResource("btn_p")\nButton/styles/disabled = SubResource("btn_d")\nButton/styles/focus = SubResource("focus")\n'
t += 'CheckBox/styles/normal = SubResource("empty")\nCheckBox/styles/hover = SubResource("empty")\nCheckBox/styles/pressed = SubResource("empty")\nCheckBox/styles/focus = SubResource("focus")\n'
t += 'PanelContainer/styles/panel = SubResource("panel")\nPanel/styles/panel = SubResource("panel")\n'
t += 'HSlider/styles/slider = SubResource("slider")\nHSlider/styles/grabber_area = SubResource("slider_fill")\nHSlider/styles/grabber_area_highlight = SubResource("slider_fill")\n'
open(f"{root}/resources/ui/theme.tres", "w").write(t)
print("theme written")
