"""Muted, slightly dirty colours typical of PS1-era games. Any '#rrggbb' string works too."""

PALETTE = {
    # wood
    "wood": "#6b4a2f", "wood_dark": "#47301f", "wood_light": "#8f6a43",
    # stone & ground
    "stone": "#7a7670", "stone_dark": "#4f4c49", "stone_light": "#a19c93",
    "dirt": "#6a5238", "sand": "#b39b6b", "mud": "#4a3a28",
    "grass": "#5b7a32", "moss": "#4d5a2e", "leaf": "#3f6b2a", "leaf_dark": "#2c4a1f",
    # metal
    "metal": "#8a8d91", "metal_dark": "#4a4d52", "iron": "#3b3d40", "rust": "#8b4a2b",
    "gold": "#c9a23f", "brass": "#a8823a", "copper": "#a0583a",
    # organic
    "bone": "#d8cfb0", "skin": "#c8916b", "skin_dark": "#8a5a3c", "flesh": "#a35d5d",
    "blood": "#6e1212", "fur": "#7a5c40", "hair_black": "#211d1c",
    # cloth & paint
    "red": "#a3262a", "cloth_red": "#7d2a2a", "blue": "#2f4f8a", "cloth_blue": "#34466e",
    "green": "#3f6b3a", "purple": "#5a3a6e", "yellow": "#c9a93a", "orange": "#c0682a",
    "white": "#d9d4c7", "grey": "#77746f", "black": "#1c1b1f", "paper": "#cfc3a0",
    # light & liquid
    "glow": "#ffcf6b", "fire": "#ff7a1a", "magic": "#7fd6ff", "toxic": "#9be23a",
    "water": "#3d6f8f", "ice": "#a9d3e0", "glass": "#8fb3b8",
}

GLOWING = {"glow", "fire", "magic", "toxic"}


def rgb(color):
    """Colour name or '#rrggbb' -> (r, g, b) in 0..1 (sRGB)."""
    if isinstance(color, (tuple, list)):
        return tuple(float(c) for c in color[:3])
    hexs = PALETTE.get(color, color)
    if not (isinstance(hexs, str) and hexs.startswith("#") and len(hexs) == 7):
        raise ValueError(f"unknown colour {color!r}: use a palette name or '#rrggbb'")
    return tuple(int(hexs[i:i + 2], 16) / 255 for i in (1, 3, 5))


def linear(c):
    """sRGB 0..1 -> linear (glTF stores colour factors in linear space)."""
    if not isinstance(c, (tuple, list)):  # numpy array
        import numpy as np
        c = np.asarray(c, float)
        return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c)
