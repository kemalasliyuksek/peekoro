"""Exports transparent sprite sheets and their click shapes for the app."""
import math
import subprocess
from pathlib import Path
from PIL import Image
from edge_peek import E, EH, edge
from poses import GY, H, MORPHS, SWEAT, W, cell, flush, walk

KEY = (1, 2, 3)
BAND = 4  # rows per click rectangle: close to the outline, few rectangles
CRATES = Path(__file__).parent.parent / "crates"
ASSETS = CRATES / "app" / "assets"


def cut_out(frame, box):
    frame = frame.crop(box).convert("RGBA")
    pixels = frame.load()
    for y in range(frame.height):
        for x in range(frame.width):
            if pixels[x, y][:3] == KEY:
                pixels[x, y] = (0, 0, 0, 0)
    return frame


def on_ground(frame):
    frame = cut_out(frame, (0, 0, W, H))
    for y in range(GY, H):  # drop the ground, keep a soft shadow so the pet does not float
        for x in range(W):
            frame.putpixel((x, y), (0, 0, 0, 70) if y == GY and 15 <= x < 38 else (0, 0, 0, 0))
    return frame


def standing(pose, f):
    return on_ground(cell(MORPHS[0], pose, f, KEY, KEY))


def walking(f, hot=False):
    return on_ground(walk(MORPHS[0], f, KEY, KEY, hot=hot))


TIP = [".oooo", "olllc", "olllc", "olllc", ".oooo"]


def paws(frame, upper, lower, heat=0.0):
    """Paws holding on to the edge from behind it, given how many pixels of each show."""
    q = MORPHS[0]
    colors = {k: flush(q[c], heat) for k, c in (("o", "d"), ("l", "l"), ("c", "c"))}
    for top, width in ((37, upper), (44, lower)):
        for y, row in enumerate(TIP):
            for x, key in enumerate(row[:width]):
                if key != ".":
                    frame.putpixel((frame.width - width + x, top + y), (*colors[key], 255))
    return frame


PAW_HEAT = 0.4


def peek(f, e=None, width=0, hot=False):
    frame = cut_out(edge(MORPHS[0], f, KEY, scene=False, e=e, hot=hot), (0, 0, E, EH))
    return paws(frame, width, width, PAW_HEAT if hot else 0)


def entering(t, hot=False):
    """From the resting paws (t=0) to looking at us (t=1): the paws reach out, the body follows."""
    u = max(0, (t - 0.15) / 0.85)
    e = u * u * (3 - 2 * u) + 0.1 * u * math.sin(math.pi * u)
    return peek(9 + 5.9 * t, e, 0 if e > 0.3 else 3 + (t > 0.05) + (t > 0.13), hot)


def peeking(hot=False):
    """0-1 let go of the edge, 2-25 come out starting from the hint, 26-43 loop while looking."""
    return [
        *(peek(9, 0, width, hot) for width in (1, 2)),
        *(entering(i / 23, hot) for i in range(24)),
        *(peek(f, hot=hot) for f in range(16, 34)),
    ]


def tapping(f):
    """Frame 0 is the resting hint, the rest is one short tap of the paws."""
    upper, lower = f in (1, 2, 3, 7, 8, 9), f in (5, 6, 7, 11, 12, 13)
    return paws(Image.new("RGBA", (4, EH)), 3 + upper, 3 + lower)


def sweating(f):
    """Frame 0 rests, red. The rest: the paws fidget, flush and drip."""
    upper, lower = f in (2, 3, 6, 7, 16, 17), f in (4, 5, 8, 9, 18, 19)
    pulse = 0.25 * math.sin(math.pi * f / 26) if f else 0
    frame = paws(Image.new("RGBA", (4, EH)), 3 + upper, 3 + lower, PAW_HEAT + pulse)
    for start, top in ((1, 42), (6, 49), (12, 42), (17, 49)):
        fallen = f - start
        y = top + max(0, fallen - 2) ** 2 * 0.45  # hangs for a moment, then falls
        if 0 <= fallen and y < EH - 2:
            for i in (0, 1):
                if frame.getpixel((2, int(y) + i))[3] == 0:
                    frame.putpixel((2, int(y) + i), (*SWEAT, 255))
    return frame


def shape(frame):
    rects = []
    for top in range(0, frame.height, BAND):
        band = frame.crop((0, top, frame.width, min(top + BAND, frame.height)))
        box = band.getchannel("A").point(lambda a: 255 if a > 100 else 0).getbbox()
        if box:
            rects.append((box[0], top + box[1], box[2] - box[0], box[3] - box[1]))
    return rects


def chasing_tail():
    """Turns after its own tail: a few steps each way, faster and faster, then a puzzled look."""
    frames, step, right = [], 0, True
    for steps in (5, 4, 3, 3, 2, 2, 2, 2):
        for _ in range(steps):
            frame = walking(step % 12)
            frames.append(frame if right else frame.transpose(Image.FLIP_LEFT_RIGHT))
            step += 2
        right = not right
    return frames + [standing(22, f) for f in range(10, 24)]


# Everything else in a mood is an act: it plays once while Peeko stands outside.
SHEET_NAMES = ("hint", "peek", "walk", "idle", "enter", "leave")

# A mood is a full set of sheets, so that Peeko looks the same way wherever it is. "enter" and
# "leave" play once between calm and the mood. See "Moods" in README.md.
MOODS = {
    "calm": {
        "hint": [tapping(f) for f in range(15)],
        "peek": peeking(),
        "walk": [walking(f) for f in range(12)],
        "idle": [standing(0, f) for f in range(24)],
        "giggle": [standing(19, f) for f in range(14)],
        "love": [standing(14, f) for f in range(24)],
        "jump": [standing(7, f) for f in range(16)],
        "wave": [standing(1, f) for f in range(18)],
        "surprise": [standing(20, f) for f in range(14)],
        "dizzy": [standing(21, f) for f in range(28)],
        "look": [standing(22, f) for f in range(24)],
        "flick": [standing(23, f) for f in range(12)],
        "chase": chasing_tail(),
    },
    "hot": {
        "hint": [sweating(f) for f in range(27)],
        "peek": peeking(hot=True),
        "walk": [walking(f, hot=True) for f in range(12)],
        "idle": [standing(9, f) for f in range(24)],
        "enter": [standing(18, f) for f in range(18)],
        "leave": [standing(17, f) for f in range(24)],
        "puff": [standing(24, f) for f in range(12)],
    },
}


def export():
    ASSETS.mkdir(parents=True, exist_ok=True)
    rust = [
        "// Generated by design/export_sprites.py. Do not edit.",
        "",
        "use crate::acts::Act;",
        "use crate::pet::{Mood, Rect, Sheet};",
        "",
    ]
    names = []
    for mood, sheets in MOODS.items():
        for name, frames in sheets.items():
            w, h = frames[0].size
            sheet = Image.new("RGBA", (w * len(frames), h))
            for i, frame in enumerate(frames):
                sheet.paste(frame, (i * w, 0))
            sheet.save(ASSETS / f"{mood}-{name}.png", optimize=True)
            print(mood, name, len(frames), (w, h))
            const = f"{mood}_{name}".upper()
            title = f"Sheet::{name.title()}"
            if name not in SHEET_NAMES:
                title = f"Sheet::Act(Act::{name.title()})"
            names.append((f"Mood::{mood.title()}", title, const))
            rust.append(f"const {const}: [&[Rect]; {len(frames)}] = [")
            rust += ["&[" + ", ".join(map(str, shape(frame))) + "]," for frame in frames]
            rust.append("];")
    rust.append(f"pub const SHEETS: [(Mood, Sheet); {len(names)}] = [")
    rust += [f"({mood}, {sheet})," for mood, sheet, _ in names]
    rust += ["];", "/// The click shape of every frame. Empty if the mood does not have the sheet."]
    rust.append("pub fn frames(mood: Mood, sheet: Sheet) -> &'static [&'static [Rect]] {")
    rust.append("match (mood, sheet) {")
    rust += [f"({mood}, {sheet}) => &{const}," for mood, sheet, const in names]
    rust += ["_ => &[],", "}", "}"]
    out = CRATES / "core" / "src" / "shapes.rs"
    out.write_text("\n".join(rust) + "\n")
    subprocess.run(["rustfmt", "--edition", "2024", out], check=True)


if __name__ == "__main__":
    export()
