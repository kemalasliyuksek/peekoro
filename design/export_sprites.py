"""Exports transparent sprite sheets in the colours of every theme, and their click shapes, for the app."""
import math
import subprocess
from multiprocessing import get_context
from pathlib import Path
from PIL import Image
import agents
import blocks
import chat
import corners
import focus
import held
import hobbies
import money
import music
import pastimes
import poses
import shell
import stretch
import themes
import wear
import weather
from edge_peek import E, EH, edge
from poses import GY, H, MORPHS, SWEAT, W, cell, flush, walk
from spin import chase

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


def on_ground(frame, shadows=((15, 38),)):
    frame = cut_out(frame, (0, 0, frame.width, H))
    for y in range(GY, H):  # drop the ground, keep a soft shadow so the pet does not float
        for x in range(frame.width):
            frame.putpixel((x, y), (0, 0, 0, 70) if y == GY and any(a <= x < b for a, b in shadows) else (0, 0, 0, 0))
    return frame


def standing(pose, f, **how):
    return on_ground(cell(MORPHS[0], pose, f, KEY, KEY, **how))


def playing(frames):
    """Whatever stands on the floor has a shadow."""
    out = []
    for frame in frames:
        pose, toys, _, _ = frame
        low = [round(x - 3) for x, y, *_ in toys if y >= GY - 4]
        shadows = [(15 + pose["dx"], 38 + pose["dx"]), *((x, x + 6) for x in low)]
        out.append(on_ground(blocks.draw(MORPHS[0], frame, KEY, KEY), shadows))
    return out


# Something falls or floats around Peeko in these
IN_THE_AIR = {**weather.ACTS, **music.ACTS}


def in_the_air(name, air=True):
    weather.Scene.air = air
    frames = IN_THE_AIR[name](MORPHS[0], KEY, KEY)
    return [on_ground(frame, ((15 + dx, 38 + dx),)) for frame, dx in frames]


SCENES = {**agents.ACTS, **money.ACTS, **pastimes.ACTS, **hobbies.ACTS, **shell.ACTS}


def on_the_wide_stage(name, alone=False):
    agents.Scene.alone = alone
    return [on_ground(frame, ground) for frame, ground in SCENES[name](MORPHS[0], KEY, KEY)]


def chatting(name, hot=False, alone=False):
    agents.Scene.alone = alone
    return [on_ground(frame, ground) for frame, ground in chat.ACTS[name](MORPHS[0], KEY, KEY, hot)]


def in_hand(name, hot=False):
    agents.Scene.alone = False  # or its legs, which are drawn like a toy, are left out
    return [on_ground(frame, ground) for frame, ground in held.SHEETS[name](MORPHS[0], KEY, KEY, hot)]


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


def peek(f, e=None, width=0, hot=False, **how):
    frame = edge(MORPHS[0], f, KEY, scene=False, e=e, hot=hot, **how)
    frame = cut_out(frame, (0, 0, E, EH))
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


def looking(mouth=None, watches=False):
    """Two rounds of the calm loop. It turns to what is new while it blinks, and back again."""
    return [
        peek(16 + f % 18, gaze=(-1, -1) if watches and 4 <= f < 32 else (0, 0), mouth=mouth if 4 <= f < 32 else None)
        for f in range(36)
    ]


MOUTH = {"s": "smile", "o": "o", "a": None, "m": "flat"}
WORDS = "aasoaomaoassoaamoaosaoamsoaaomaaaaaa"


def peek_talk():
    """Two rounds of the calm loop in which only the mouth moves, so it can be said again and again."""
    return [peek(16 + f % 18, mouth=MOUTH[sound]) for f, sound in enumerate(WORDS)]


def peek_enter():
    """One round of the calm loop in which it blushes. The hot loop follows."""
    return [peek(16 + f, hot=f > 7, heat=min(1, max(0, f - 1) / 11), shut=5 <= f <= 7) for f in range(18)]


def peek_leave():
    """Shakes the sweat off while the colour fades. The calm loop follows."""
    frames = []
    for f in range(18):
        swing = (0, 0, 1, -1, 2, -2, 2, -2, 1, -1, 0)[f] if f < 11 else 0
        heat = 1 if f < 3 else max(0, 1 - (f - 2) / 11)
        frame = peek(16 + f, hot=f < 2, heat=heat, shake=swing, shut=2 <= f <= 10)
        for start, side in ((3, -1), (4, 1), (6, -1), (7, 1), (8, -1)):  # drops fly off
            t = f - start
            if 0 <= t < 6:
                x = 33 + side * (9 + 2.6 * t)
                y = 25 - 2 * t + 0.7 * t * t
                for i in (0, 1):
                    if 0 <= x < E and 0 <= y + i < EH:
                        frame.putpixel((int(x), int(y) + i), (*SWEAT, 255))
        frames.append(frame)
    return frames


def paws_changing(f, count, warming):
    """The colour of the resting paws comes or goes, with one small move of each."""
    share = (f + 1) / (count + 1)
    upper, lower = f in (3, 4, 5), f in (6, 7, 8)
    heat = PAW_HEAT * (share if warming else 1 - share)
    return paws(Image.new("RGBA", (4, EH)), 3 + upper, 3 + lower, heat)


def tapping(f):
    """Frame 0 is the resting hint, the rest is one short tap of the paws."""
    upper, lower = f in (1, 2, 3, 7, 8, 9), f in (5, 6, 7, 11, 12, 13)
    return paws(Image.new("RGBA", (4, EH)), 3 + upper, 3 + lower)


def reading(name):
    return [cut_out(frame, (0, 0, E, EH)) for frame in focus.SHEETS[name](MORPHS[0], KEY)]


def at_the_corner(name):
    return [cut_out(frame, (0, 0, E, EH)) for frame in corners.ACTS[name](MORPHS[0], KEY)]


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


def flipped(frame):
    return frame.transpose(Image.FLIP_LEFT_RIGHT)


def turning(pose=0):
    """From facing us to walking right."""
    return [standing(pose, 0, turn=1), standing(pose, 0, turn=2)]


def arriving(pose=0):
    """From walking left to facing us. The tail passes behind the body to its other side."""
    with wear.mirrored():
        turned = [flipped(standing(pose, 0, turn=2, tail=0.7)), flipped(standing(pose, 0, turn=1, tail=0.35))]
    return [
        *turned,
        standing(pose, 0, tail=0.35),
        standing(pose, 0, tail=0.7),
    ]


def with_arms(frames):
    """The arms lift before the pose and sink after it."""
    lift = [standing(30, 0), standing(30, 1)]
    return lift + frames + lift[::-1]


def chasing_tail():
    """Notices its tail, goes round after it twice, then looks puzzled."""
    noticing = [standing(22, f) for f in range(9)]
    round_and_round = [on_ground(frame) for frame in chase(MORPHS[0], KEY, KEY)]
    return noticing + round_and_round + [standing(22, f) for f in range(10, 24)]


# Everything else in a mood is an act: it plays once while Peeko stands outside.
SHEET_NAMES = (
    "hint", "peek", "walk", "idle", "sleep", "turn", "arrive", "pick_up", "held", "put_down",
    "enter", "leave", "peek_enter", "peek_leave", "hint_enter", "hint_leave",
    "peek_rain", "peek_snow", "peek_ask", "peek_done", "peek_hungry", "peek_fed",
    "peek_rise", "peek_sink", "peek_talk", *(f"read_{name}" for name in focus.SHEETS),
)  # fmt: skip


# A mood is a full set of sheets, so that Peeko looks the same way wherever it is. "enter" and
# "leave" play once between calm and the mood. See "Moods" in README.md.
def moods():
    return {
        "calm": {
            "hint": [tapping(f) for f in range(15)],
            "peek": peeking(),
            "walk": [walking(f) for f in range(12)],
            "idle": [standing(0, f) for f in range(24)],
            "giggle": [standing(19, f) for f in range(14)],
            "turn": turning(),
            "arrive": arriving(),
            **{name: in_hand(name) for name in held.SHEETS},
            "love": with_arms([standing(14, f) for f in range(24)]),
            "jump": with_arms([standing(7, f) for f in range(16)]),
            "wave": with_arms([standing(1, f) for f in range(18)]),
            "surprise": [standing(20, f) for f in range(14)],
            "dizzy": [standing(21, f) for f in range(28)],
            "look": [standing(22, f) for f in range(24)],
            "flick": [standing(23, f) for f in range(12)],
            "chase": chasing_tail(),
            "sit": playing(blocks.sitting()),
            "blocks_fall": playing(blocks.play()),
            "blocks_stand": playing(blocks.play("stand")),
            "yawn": [standing(26, f) for f in range(22)],
            "doze": [standing(27, f) for f in range(30)],
            "sleep": [standing(25, f) for f in range(36)],  # loops; "dream" fits in between
            "dream": [standing(29, f) for f in range(36)],
            "wake": [standing(28, f) for f in range(28)],
            "stretch": [on_ground(frame) for frame, _ in stretch.stretch(MORPHS[0], KEY, KEY)],
            **{name: in_the_air(name) for name in IN_THE_AIR},
            **{name: on_the_wide_stage(name) for name in SCENES},
            **{name: chatting(name) for name in chat.ACTS},
            **{f"corner_{name}": at_the_corner(name) for name in corners.ACTS},
            **{f"read_{name}": reading(name) for name in focus.SHEETS},
            "peek_talk": peek_talk(),
            **{f"peek_{kind}": weather.clouded(looking(), kind) for kind in ("rain", "snow")},
            **{f"peek_{kind}": agents.heralded(looking(agents.HERALDS[kind], True), kind) for kind in agents.HERALDS},
            **{f"peek_{kind}": money.heralded(looking(money.HERALDS[kind], True), kind) for kind in money.HERALDS},
        },
        "hot": {
            "hint": [sweating(f) for f in range(27)],
            "peek": peeking(hot=True),
            "walk": [walking(f, hot=True) for f in range(12)],
            "idle": [standing(9, f) for f in range(24)],
            "turn": turning(9),
            "arrive": arriving(9),
            **{name: in_hand(name, hot=True) for name in held.SHEETS},
            "enter": [standing(18, f) for f in range(18)],
            "leave": [standing(17, f) for f in range(24)],
            "peek_enter": peek_enter(),
            "peek_leave": peek_leave(),
            "hint_enter": [paws_changing(f, 14, True) for f in range(14)],
            "hint_leave": [paws_changing(f, 14, False) for f in range(14)],
            "puff": [standing(24, f) for f in range(12)],
            **{name: chatting(name, hot=True) for name in chat.ACTS},
        },
    }


# Click shapes that are not those of the picture: what falls or swims past Peeko takes no clicks
def shapes():
    return {
        **{("calm", name): in_the_air(name, air=False) for name in IN_THE_AIR},
        **{("calm", name): on_the_wide_stage(name, alone=True) for name in SCENES},
        **{(mood, name): chatting(name, mood == "hot", alone=True) for mood in ("calm", "hot") for name in chat.ACTS},
        # It is over soon once somebody comes to the edge, so only the paws count
        **{("calm", f"corner_{name}"): [paws(Image.new("RGBA", (E, EH)), 3, 3) for _ in at_the_corner(name)] for name in corners.ACTS},
        **{("calm", f"read_{name}"): [paws(Image.new("RGBA", (E, EH)), 3, 3) for _ in reading(name)] for name in focus.SHEETS},
        **{("calm", f"peek_{kind}"): looking() for kind in ("rain", "snow", *agents.HERALDS, *money.HERALDS)},
    }


def draw(theme):
    """Writes every sheet in the colours of a theme and returns their names, sizes and click shapes."""
    MORPHS[0] = themes.PETS[theme]
    poses.BLUSH[0] = MORPHS[0].get("blush")
    folder = ASSETS / theme
    folder.mkdir(parents=True, exist_ok=True)
    own, done = shapes(), []
    for mood, sheets in moods().items():
        for name, frames in sheets.items():
            w, h = frames[0].size
            sheet = Image.new("RGBA", (w * len(frames), h))
            for i, frame in enumerate(frames):
                sheet.paste(frame, (i * w, 0))
            sheet.save(folder / f"{mood}-{name}.png", optimize=True)
            done.append((mood, name, (w, h), [shape(frame) for frame in own.get((mood, name), frames)]))
    return done


def export():
    with get_context("spawn").Pool(len(themes.PETS)) as pool:
        first, *others = pool.map(draw, themes.PETS, chunksize=1)
    # The app has only one set of click shapes
    assert all(other == first for other in others), "a theme changes more than the colours"
    rust = [
        "// Generated by design/export_sprites.py. Do not edit.",
        "",
        "use crate::acts::Act;",
        "use crate::corners::Corner;",
        "use crate::pet::{Mood, Rect, Sheet};",
        "",
    ]
    names = []
    for mood, name, size, rects in first:
        print(mood, name, len(rects), size)
        const = f"{mood}_{name}".upper()
        title = f"Sheet::{name.title().replace('_', '')}"
        if name.startswith("corner_"):
            title = f"Sheet::Corner(Corner::{name.removeprefix('corner_').title()})"
        elif name not in SHEET_NAMES:
            title = f"Sheet::Act(Act::{name.title().replace('_', '')})"
        names.append((f"Mood::{mood.title()}", title, const))
        rust.append(f"const {const}: [&[Rect]; {len(rects)}] = [")
        rust += ["&[" + ", ".join(map(str, frame)) + "]," for frame in rects]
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
    themes.export()
    shell.picture().save(ASSETS / "shell.png", optimize=True)
    subprocess.run(["rustfmt", "--edition", "2024", out], check=True)


if __name__ == "__main__":
    export()
