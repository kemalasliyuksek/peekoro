"""Peeko in the hand: picked up, carried along the edge, and put down again."""
import math
from pathlib import Path
from PIL import Image
import chat
from agents import EDGE, between, ease
from poses import BG, GY, H, MORPHS, SWEAT, cell
from stage import Scene

KEY = (1, 2, 3)
LIFT = 5  # how far its feet are off the ground
BEATS = 8  # frames until the legs have swung there and back
# How fast it is carried, from being pulled up (0) to being let down (8). The app goes from one to the
# next, never further, so nothing jumps.
STILL = 4
UP = {"perk": -0.6, "swish": 4, "paws": ((3, 5), (16, 5)), "legs": (4, -1), "mouth": "flat", "look": (0, -1)}
REST = {"perk": 0.1, "swish": 0, "paws": ((0, 3), (19, 3)), "legs": (3, 0), "mouth": "smile", "look": (0, 0)}
DOWN = {"perk": 0.85, "swish": -4, "paws": ((-2, -2), (21, -2)), "legs": (2, 1), "mouth": "open", "look": (0, 1)}


def pose(speed):
    """The face changes once it is fast, all else little by little."""
    share, far = abs(speed - STILL) / STILL, UP if speed < STILL else DOWN
    mix = lambda a, b: between(a, b, share)  # noqa: E731
    return {
        "perk": mix(REST["perk"], far["perk"]), "swish": mix(0, far["swish"]), "soft": speed < STILL,
        "paws": [tuple(round(mix(a, b)) for a, b in zip(*pair)) for pair in zip(REST["paws"], far["paws"])],
        "legs": [round(mix(a, b)) for a, b in zip(REST["legs"], far["legs"])],
        "mouth": (far if share > 0.6 else REST)["mouth"], "look": (far if share > 0.3 else REST)["look"],
        # The hand has the head. The body comes after it
        "hb": (speed > STILL + 1) - (speed < STILL - 1),
    }  # fmt: skip


def hangs(s, legs, swing):
    """Legs that have no ground below them, in place of the feet."""
    q, (long, apart) = s.q, legs
    top = s.body + 7
    for side, x in ((-1, s.left + 4), (1, s.left + 15)):
        s.box(x, top, 3, GY - top, s.bg)
        for j in range(long):
            far = (j + 1) / long
            by = round(far * (swing * side + apart * side) + far * swing * 0.4)
            s.box(x + by, top + j, 3, 1, q["d"] if j == long - 1 else q["c"])
            if j < long - 1:
                s.dot(x + by, top + j, q["l"])


def scene(q, bg, gr, heat=False, f=0, **pose):
    """In the heat it stays as tired and red as it was on the ground."""
    pose = {"mouth": "smile", **pose}
    if not heat:
        return Scene(q, bg, gr, **pose)
    pose = {**pose, **chat.hot(f, heat), "soft": True, "perk": pose.get("perk", 0) - 0.35}
    pose["mouth"] = {"smile": "wavy", "flat": "wavy"}.get(pose["mouth"], pose["mouth"])
    if pose.get("eyes", "open") in ("open", "happy"):
        pose.update(eyes="half", look=(0, 0))  # the lids do not move with the eyes
    s = Scene(q, bg, gr, **pose)
    for x, late in ((s.cx - 10, 0), (s.cx + 9, 4)):
        fallen = (f + late) % 8
        if fallen < 6:
            s.box(x, s.head + 2 + fallen // 2, 1, 2, SWEAT)
    return s


def held(q, bg, gr, speed=STILL, beat=0, lift=LIFT, heat=False, **more):
    how = {**pose(speed), **more}
    swing = math.sin(beat / BEATS * 2 * math.pi)
    calm = 1 - abs(speed - STILL) / STILL
    (a, b), (c, d) = how.pop("paws")
    legs = how.pop("legs")
    sway = round(swing * calm)
    flutter = 0.12 * math.sin(beat / BEATS * 4 * math.pi) * (1 - calm)
    how["perk"] += flutter + 0.08 * swing * calm
    how["swish"] += 1.5 * math.sin((beat - 2) / BEATS * 2 * math.pi)
    s = scene(q, bg, gr, heat, beat, jump=lift + how["hb"], left=(a, b + max(0, sway)), right=(c, d + max(0, -sway)), **how)
    hangs(s, legs, swing * (0.6 + 0.6 * calm))
    return s.im


# Once each. The first begins from standing, the last ends there
def picked_up(q, bg, gr, heat=False):
    stand = lambda **how: scene(q, bg, gr, heat, **how).im  # noqa: E731
    return [
        stand(hb=1, eyes="wide", mouth="breath", perk=-0.2),
        stand(jump=1, eyes="wide", mouth="breath", perk=-0.1),
        held(q, bg, gr, 3, 0, 3, eyes="wide", mouth="breath", heat=heat),
        held(q, bg, gr, 2, 1, LIFT, eyes="wide", mouth="breath", heat=heat),
        held(q, bg, gr, 3, 2, eyes="wide", mouth="breath", heat=heat),
        held(q, bg, gr, STILL, 3, eyes="shut", mouth="smile", heat=heat),
    ]


def put_down(q, bg, gr, heat=False):
    stand = lambda **how: scene(q, bg, gr, heat, **how).im  # noqa: E731
    return [
        held(q, bg, gr, STILL + 1, 0, 4, heat=heat),
        held(q, bg, gr, STILL + 2, 0, 2, legs=(2, 0), heat=heat),
        stand(hb=2, eyes="squeezed", mouth="flat", perk=0.5, left=(-1, 1), right=(20, 1)),
        stand(hb=2, eyes="squeezed", mouth="flat", perk=-0.4),
        stand(hb=1, eyes="shut", mouth="smile", perk=-0.2),
        stand(hb=0, eyes="shut", mouth="smile", perk=0.3),
        stand(lean=1, eyes="happy", perk=0.3),
        stand(lean=-1, eyes="happy", perk=0.2),
        stand(lean=1, eyes="happy", perk=0.3),
        stand(lean=0, eyes="happy", perk=0.2),
        stand(lean=0, hb=1, eyes="happy", perk=0.15),
        stand(eyes="open", perk=0.1),
    ]


CALM_BEATS = 3 * BEATS
SHADOW = ((15, 38),)


def carried(q, bg, gr, heat=False):
    """All in one sheet, so that nothing is loaded on the way: first it is held still, looks around
    and blinks, then come the other speeds from being pulled up to being let down, `BEATS` frames each."""
    still = [
        held(q, bg, gr, STILL, f, heat=heat, **({"look": (-1, 0)} if 8 <= f < 15 else {}), **({"eyes": "shut"} if f in (4, 5) else {}))
        for f in range(CALM_BEATS)
    ]
    return still + [held(q, bg, gr, speed, f, heat=heat) for speed in range(2 * STILL + 1) if speed != STILL for f in range(BEATS)]


# With what is below its feet
SHEETS = {
    "pick_up": lambda *how: [(im, SHADOW if i < 2 else ()) for i, im in enumerate(picked_up(*how))],
    "held": lambda *how: [(im, ()) for im in carried(*how)],
    "put_down": lambda *how: [(im, SHADOW if i > 1 else ()) for i, im in enumerate(put_down(*how))],
}


# ---------------------------------------------------------------- how it looks on a screen
TALL = 122
AT = 25  # where it is held, on its forehead
HAND = [
    "..kk.kk.kk..", ".kwwkwwkwwk.", ".kwwkwwkwwkk", ".kwwwwwwwkwk", "kkwwwwwwwwwk", "kwwwwwwwwwwk", "kwwwwwwwwwwk", ".kwwwwwwwwk.", "..kwwwwwwk..", "..kkkkkkkk..",
]  # fmt: skip
OPEN = [
    "...kk.kk....", "..kwwkwwkk..", "k.kwwkwwkwk.", "wkkwwkwwkwkk", "kwkwwwwwkwwk", ".kwwwwwwwwwk", ".kwwwwwwwwwk", "..kwwwwwwwk.", "...kwwwwwk..", "...kkkkkkk..",
]  # fmt: skip


def journey():
    """Its place, its picture, how much of the panel is there, where the hand is and whether it holds.
    Two steps for every picture, as the app moves more often than it draws anew."""
    q, how = MORPHS[0], (KEY, KEY)
    idle = [cell(q, 0, f, *how) for f in range(24)]
    steps, place, beat, speed = [], 6.0, 0, STILL
    for i in range(20):
        steps.append((place, idle[i // 2], 1, between(60, AT, ease(min(1, i / 14))), False, 5))
    for i in range(12):
        steps.append((place, picked_up(q, *how)[i // 2], 1 - min(1, i / 4), AT, True, 5 - min(5, max(0, i - 2))))
    for goal, count in ((6, 12), (70, 26), (70, 26), (22, 18), (22, 16), (46, 12), (46, 14)):
        start, last = place, place
        for i in range(count):
            place = between(start, goal, ease((i + 1) / count))
            wanted = STILL + max(-4, min(4, round((place - last) / 0.7)))
            last = place
            beat += i % 2 == 0
            speed += (wanted > speed) - (wanted < speed)
            look = {"look": (-1, 0)} if speed == STILL and beat // 7 % 3 == 1 else {}
            shut = {"eyes": "shut"} if speed == STILL and beat % 19 in (3, 4) else {}
            steps.append((place, held(q, *how, speed, beat % BEATS, **look, **shut), 0, AT, True))
    for i in range(24):
        steps.append((place, put_down(q, *how)[i // 2], min(1, (i + 1) / 4), between(AT, 60, ease(max(0, i - 6) / 18)), False))
    steps += [(place, idle[i // 2], 1, 60, False) for i in range(16)]
    return steps


def shown(step, bg, size):
    place, peeko, panel, hand, holds, *low = step
    im = Image.new("RGB", (EDGE * size, TALL * size), bg)
    put = lambda x, y, w, h, c: im.paste(c, (round(x), round(y), round(x + w), round(y + h)))  # noqa: E731
    top = round(place * size)
    if panel:
        fade = lambda c: tuple(round(between(a, b, panel)) for a, b in zip(bg, c))  # noqa: E731
        put(0, top + GY * size, (EDGE - 2) * size, 22 * size, fade((232, 128, 160)))
        put(0, top + (GY + 1) * size, (EDGE - 3) * size, 20 * size, fade((44, 38, 50)))
    big = peeko.crop((0, 0, EDGE if peeko.width > EDGE else peeko.width, GY)).resize((min(EDGE, peeko.width) * size, GY * size), 0)
    mask = Image.new("L", big.size, 255)
    mask.putdata([0 if pixel == KEY else 255 for pixel in big.get_flattened_data()])
    im.paste(big, (0, top), mask)
    if hand < 60:
        dot, rows = size / 2.4, HAND if holds else OPEN
        for j, row in enumerate(rows):
            for i, k in enumerate(row):
                if k != ".":
                    put(hand * size - 4 * dot + i * dot, top + (14 + sum(low)) * size + j * dot, dot + 0.5, dot + 0.5, (20, 20, 24) if k == "k" else (255, 255, 255))
    return im


if __name__ == "__main__":
    size = 5
    frames = []
    for step in journey():
        pair = [shown(step, ground, size) for ground in (BG, (246, 246, 248))]
        sheet = Image.new("RGB", (2 * EDGE * size + 8, TALL * size), (20, 20, 22))
        for i, im in enumerate(pair):
            sheet.paste(im, (i * (EDGE * size + 8), 0))
        frames.append(sheet)
    frames[0].save(Path(__file__).parent / "gifs" / "held.gif", save_all=True, append_images=frames[1:], duration=50, loop=0)
    print(len(frames))
