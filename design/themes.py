"""The themes: a palette for Peeko and the colours of the app around it. Writes Colours.qml for the app.

The app's colours are chosen by hand for rose only. The others keep their lightness, so that
everything stays as easy to read, and get the hue of the theme.
"""
import math
from pathlib import Path
from poses import K, MORPHS, M

QML = Path(__file__).parent.parent / "crates" / "app" / "qml" / "Colours.qml"


def pet(c, l, d, w, g, g2, eye=K, cheek=None, mouth=None, blush=None):
    """c body, l light, d dark, w belly, g gills, g2 their light side. Reddening in the heat passes through
    blush, because green or purple would turn grey on the way to red."""
    morph = M("", c, l, d, w, g, g2, eye=eye, cheek=cheek)
    return {**morph, "m": mouth or g, "blush": blush}


# In the order of the setting (COLOUR in crates/core/src/settings.rs)
PETS = {
    "rose": MORPHS[0],
    "lavender": pet((190, 172, 220), (216, 202, 240), (150, 130, 186), (228, 218, 244), (128, 84, 160), (176, 128, 204),
                    blush=(240, 120, 130)),
    "gold": pet((250, 208, 104), (255, 232, 158), (220, 168, 66), (255, 240, 196), (214, 92, 70), (250, 148, 112),
                eye=(110, 34, 48), cheek=(248, 160, 110)),
    "mint": pet((146, 226, 170), (200, 248, 208), (92, 182, 130), (220, 252, 220), (30, 150, 124), (92, 212, 176),
                eye=(20, 52, 44), blush=(250, 160, 100)),
    "ocean": pet((156, 200, 244), (198, 226, 254), (112, 158, 212), (220, 238, 255), (56, 88, 188), (104, 146, 238),
                 cheek=(236, 160, 190), blush=(244, 130, 140)),
    "coal": pet((114, 111, 140), (152, 149, 178), (88, 85, 112), (142, 142, 166), (116, 74, 152), (170, 124, 208),
                eye=(14, 12, 20), cheek=(140, 104, 160), mouth=(214, 170, 240)),
}  # fmt: skip

# By day and by night
ROSE = {
    "fill": ("#fff8f6", "#2b2530"),
    "line": ("#c2788c", "#dd8fa3"),
    "ink": ("#3a2a33", "#f6e9ec"),
    "soft": ("#85707b", "#b39fa9"),
    "empty": ("#f1dcdf", "#443a48"),
    "bar": ("#e0587d", "#f47797"),
    "cord": ("#a9808f", "#a8899a"),
    "alarm": ("#d2500a", "#ff8a3d"),
    "snow": ("#8fb4d8", "#ffffff"),
    "wet": ("#4a78c4", "#8db4f2"),
    # What `bar` turns to and back while a card rings
    "ring": ("#6b1233", "#ffffff"),
    # What the user says
    "mine": ("#b04a70", "#a04366"),
    "mineLine": ("#8c3557", "#f0b6c5"),
    "mineInk": ("#fff6f8", "#fff6f8"),
    "mineSoft": ("#ecc0cd", "#ecc0cd"),
    # Only in the window. Its smaller text and its controls need more contrast.
    "side": ("#fbecec", "#231e28"),
    "card": ("#ffffff", "#352d3b"),
    "well": ("#f8e8ea", "#28222d"),
    "picked": ("#f7d6dc", "#3d3344"),
    "note": ("#6d5863", "#b39fa9"),
    "strong": ("#c23560", "#f47797"),
    "chosen": ("#ffffff", "#2b1620"),
    "frame": ("#a08490", "#8f7d92"),
    "track": ("#ecd3d8", "#51455a"),
}
VIVID = {"line", "bar", "strong", "mine", "mineLine", "mineSoft", "cord", "ring"}
# These have a meaning of their own
SAME = {"alarm", "snow", "wet"}

# The hue in degrees, and by day and by night how strong the vivid colours and the quiet ones are
# compared to rose, and how much lighter the vivid ones are
SHADES = {
    "lavender": (305, (0.80, 0.80), (1.0, 1.0), (-0.03, 0.0)),
    "gold": (70, (0.95, 0.95), (1.25, 0.62), (0.0, 0.03)),
    "mint": (162, (0.72, 0.72), (1.0, 0.62), (-0.03, 0.02)),
    "ocean": (256, (0.85, 0.85), (1.0, 0.9), (-0.02, 0.0)),
    "coal": (302, (0.36, 0.36), (0.3, 0.25), (-0.07, 0.02)),
}
# What does not work out that way, by hand. Gold is close to the orange of the alarm, so that one is
# red there, and gold itself yellower at night. None keeps what was worked out.
OWN = {
    "gold": {
        "alarm": ("#c42a22", "#ff7a66"),
        "bar": (None, "#f2b63c"),
        "strong": (None, "#f2b63c"),
        "mine": ("#a65a12", None),
        "mineLine": ("#7d400a", None),
    }
}

# What has to be readable on what, and the contrast it needs at least
READABLE = [
    ("ink", "fill", 7), ("soft", "fill", 4), ("alarm", "fill", 4), ("bar", "fill", 3), ("line", "fill", 3),
    ("ink", "card", 7), ("note", "card", 4.5), ("note", "side", 4.5), ("ink", "picked", 7), ("strong", "card", 4.5),
    ("strong", "picked", 3.5), ("chosen", "strong", 4.5), ("mineInk", "mine", 4.5), ("mineSoft", "mine", 3),
]  # fmt: skip


def linear(code):
    parts = [int(code[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    return [v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in parts]


def lightness_and_strength(code):
    """L and C of the colour in Oklch."""
    r, g, b = linear(code)
    x = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b) ** (1 / 3)
    y = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b) ** (1 / 3)
    z = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b) ** (1 / 3)
    return (
        0.2104542553 * x + 0.793617785 * y - 0.0040720468 * z,
        math.hypot(1.9779984951 * x - 2.428592205 * y + 0.4505937099 * z,
                   0.0259040371 * x + 0.7827717662 * y - 0.808675766 * z),
    )  # fmt: skip


def from_oklch(light, strength, hue):
    """As strong as wished, or as strong as a screen can show it."""
    while True:
        a, b = strength * math.cos(math.radians(hue)), strength * math.sin(math.radians(hue))
        x = (light + 0.3963377774 * a + 0.2158037573 * b) ** 3
        y = (light - 0.1055613458 * a - 0.0638541728 * b) ** 3
        z = (light - 0.0894841775 * a - 1.291485548 * b) ** 3
        parts = (
            4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z,
            -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z,
            -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z,
        )
        if strength <= 0 or all(-0.0005 <= v <= 1.0005 for v in parts):
            break
        strength = max(0, strength - 0.002)
    parts = [min(1, max(0, v)) for v in parts]
    parts = [12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055 for v in parts]
    return "#" + "".join(f"{round(255 * v):02x}" for v in parts)


def colours(theme):
    if theme == "rose":
        return ROSE
    hue, vivid, quiet, lighter = SHADES[theme]
    result = {}
    for name, pair in ROSE.items():
        shades = []
        for time, code in enumerate(pair):
            light, strength = lightness_and_strength(code)
            if name in VIVID:
                # White text stands on what the user says, so it never gets lighter
                more = 0 if name == "mineSoft" else lighter[time]
                light = min(1, light + (min(0, more) if name.startswith("mine") else more))
            shades.append(from_oklch(light, strength * (vivid if name in VIVID else quiet)[time], hue))
        result[name] = pair if name in SAME else tuple(shades)
    for name, pair in OWN.get(theme, {}).items():
        result[name] = tuple(own or found for own, found in zip(pair, result[name]))
    return result


def contrast(one, other):
    high, low = sorted((0.2126 * r + 0.7152 * g + 0.0722 * b for r, g, b in map(linear, (one, other))), reverse=True)
    return (high + 0.05) / (low + 0.05)


def export():
    lines = [
        "// Generated by design/themes.py. Do not edit.",
        "import QtQuick",
        "",
        "// The colours of every theme, by day and by night.",
        "QtObject {",
        "    readonly property var themes: ({",
    ]
    for theme in PETS:
        shades = colours(theme)
        for front, back, least in READABLE:
            for time in (0, 1):
                found = contrast(shades[front][time], shades[back][time])
                assert found >= least, f"{theme}: {front} on {back} has only {found:.1f}"
        lines.append(f'            "{theme}": {{')
        lines += [f'                "{name}": ["{day}", "{night}"],' for name, (day, night) in shades.items()]
        lines[-1] = lines[-1].rstrip(",")
        lines.append("            },")
    lines[-1] = lines[-1].rstrip(",")
    QML.write_text("\n".join([*lines, "        })", "}"]) + "\n")


if __name__ == "__main__":
    export()
