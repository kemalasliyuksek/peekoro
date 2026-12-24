"""Peeko in a chat: thinks about a question, has an answer or gives up, and talks."""
import math
from pathlib import Path
from PIL import Image
from poses import BG, GR, GY, H, K, MORPHS, SWEAT, cell
from agents import EDGE, Scene
from money import mix

# The rim keeps the cloud visible on a light desktop
CLOUD, SHADE, RIM = (250, 249, 244), (206, 210, 226), (132, 142, 178)
GREY, GREY_D, GREY_R = (178, 180, 192), (150, 152, 168), (112, 116, 136)
AIR, AIR_L = (112, 164, 226), (158, 198, 242)
# The cloud as it grows. Its middle is at MIDDLE.
CLOUDS = [
    ["ccc", "ccs", "css"],
    ["..ccc..", ".cccccc", "ccccccc", "ccccccs", ".sssss."],
    ["..ccc.ccc..", ".ccccccccc.", "ccccccccccc", "ccccccccccc", "ccccccccccs", ".cccccccss.", "..sss.sss.."],
    ["...cccc..ccc...", "..cccccccccccc.", ".cccccccccccccc", "ccccccccccccccc", "ccccccccccccccc", "ccccccccccccccc", "cccccccccccccss", ".ccccccccccsss.", "..ssss.ssss...."],
]
MIDDLE = (45, 5)
LOOP = 32


def cloud(s, size, drift=0, dots=(), grey=0.0, down=0):
    rows = CLOUDS[size]
    left, top = MIDDLE[0] - len(rows[0]) // 2, MIDDLE[1] - len(rows) // 2 + drift + down
    light, dark, rim = (mix(a, b, grey) for a, b in ((CLOUD, GREY), (SHADE, GREY_D), (RIM, GREY_R)))

    def inside(i, j):
        return 0 <= j < len(rows) and 0 <= i < len(rows[0]) and rows[j][i] != "."

    for j, row in enumerate(rows):
        for i, k in enumerate(row):
            if k != ".":
                outer = not all(inside(i + a, j + b) for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)))
                s.dot(left + i, top + j, rim if outer else light if k == "c" else dark)
    for i, up in enumerate(dots):
        s.box(left + 3 + i * 4, top + 4 - up, 2, 2, K)


def puffs(s, count, drift=0, grey=0.0):
    """The little ones between the head and the cloud, the lowest first."""
    c = mix(mix(RIM, CLOUD, 0.35), GREY_R, grey)
    if count > 0:
        s.box(36, 15, 1, 1, c)
    if count > 1:
        s.box(37, 12 + drift, 2, 2, c)


def hot(f, heat):
    """What the hot mood adds to a pose."""
    return {"heat": 0.85 + 0.12 * math.sin(f / 24 * 4 * math.pi)} if heat else {}


def scene(q, bg, gr, f, heat, **pose):
    pose = {"mouth": "smile", "perk": 0.0, "soft": True, **pose, **hot(f, heat)}
    awake = pose.pop("awake", False)
    if heat:
        pose["perk"] -= 0.35
        if pose["mouth"] in ("smile", "flat"):
            pose["mouth"] = "wavy"
        if pose.get("eyes", "open") == "open" and not awake:
            pose["eyes"] = "half"
            pose["look"] = (0, 0)  # the lids do not move with the eyes
    s = Scene(q, bg, gr, **pose)
    if heat:
        for x, d in ((s.cx - 10, 0), (s.cx + 9, 6)):
            fallen = (f + d) % 12
            if fallen < 8:
                s.box(x, s.head + 2 + fallen // 2, 1, 2, SWEAT)
    return s


def begin(q, bg, gr, heat=False):
    """Looks up and tilts its head. The cloud grows out of two puffs."""
    frames = []
    for f in range(8):
        pose = {"hb": 1 if f in (1, 2) else 0, "perk": 0.12 * min(1, f / 5), "mouth": "smile" if f < 2 else "flat"}
        if f == 1:
            pose["eyes"] = "shut"
        if f >= 2:
            pose["look"] = (1, -1)
        if f >= 3:
            pose["lean"] = -1
        s = scene(q, bg, gr, f, heat, **pose)
        puffs(s, max(0, f - 1))
        if f >= 4:
            cloud(s, f - 4, dots=(0, 0, 0) if f == 7 else ())
        frames.append((s.im, s.ground))
    return frames


def think(q, bg, gr, heat=False):
    """Loops. Looks to one side, then to the other, while three dots hop in the cloud."""
    frames = []
    for f in range(LOOP):
        half = LOOP // 2
        at, side = f % half, 1 if f < half else -1
        turning = at >= half - 2
        pose = {
            "look": (0, -1) if turning else (side, -1),
            "lean": 0 if turning else -side,
            "hb": 1 if at in (5, 6, 7, 8, half - 1) else 0,
            "mouth": "breath" if at in (9, 10) else "flat",  # hm
            "awake": 3 <= at < 11,  # looks up in spite of the heat
            "perk": 0.12 + 0.12 * math.sin(f / LOOP * 4 * math.pi),
        }
        if at == half - 1:
            pose["eyes"] = "shut"
        s = scene(q, bg, gr, f, heat, **pose)
        drift = round(0.8 * math.sin(f / LOOP * 2 * math.pi))
        puffs(s, 2, drift)
        beat = f % 8
        cloud(s, 3, drift, [1 if beat in (2 * i + 1, 2 * i + 2) else 0 for i in range(3)])
        frames.append((s.im, s.ground))
    return frames


def found(q, bg, gr, heat=False):
    """Has it: the cloud bursts like an air bubble, the gills flick up."""
    frames = []
    for f in range(9):
        pose = {
            "look": (1, -1) if f < 3 else (0, 0),
            "lean": -1 if f == 0 else 0,
            "eyes": "wide" if 1 <= f < 4 else "open",
            "mouth": "flat" if f == 0 else "breath" if f < 3 else "open" if f < 6 else "smile",
            "perk": (0.12, 0.3, 0.5, 0.6, 0.5, 0.35, 0.2, 0.1, 0)[f],
            "jump": (0, 0, 1, 2, 1, 0, 0, 0, 0)[f],
            "hb": 1 if f in (1, 5) else 0,
        }
        s = scene(q, bg, gr, f, heat, **pose)
        if f < 2:
            puffs(s, 2 - f)
            cloud(s, 3, dots=(1, 1, 1) if f else (0, 0, 0))
        else:
            out = f - 1
            for i in range(8):
                if out < 5:
                    a = i * math.pi / 4 + 0.3
                    x, y = MIDDLE[0] + math.cos(a) * (4 + out * 0.8), MIDDLE[1] + math.sin(a) * (2.5 + out * 0.4) + out * 0.4
                    size = 2 if out < 3 and i % 2 == 0 else 1
                    s.box(round(x), round(y), size, size, AIR if i % 2 else AIR_L)
        frames.append((s.im, s.ground))
    return frames


def give_up(q, bg, gr, heat=False):
    """No answer: the cloud turns grey, sinks and thins out. The gills hang for a moment."""
    frames = []
    for f in range(14):
        sad = min(1, f / 4, (13 - f) / 4)
        pose = {
            "look": (1, -1) if f < 3 else (0, 1) if f < 10 else (0, 0),
            "lean": -1 if f == 0 else 0,
            "hb": 1 if 3 <= f < 11 else 0,
            "mouth": "flat" if f < 4 else "sad" if f < 10 else "flat" if f < 12 else "smile",
            "perk": 0.12 * (1 - min(1, f / 3)) - 0.75 * sad,
        }
        if f in (3, 10):
            pose["eyes"] = "shut"
        s = scene(q, bg, gr, f, heat, **pose)
        if f < 8:
            grey = min(1, f / 3)
            puffs(s, max(0, 2 - f // 2), grey=grey)
            cloud(s, 3 - f // 2, dots=(0, 0, 0) if f < 2 else (), grey=grey, down=f // 2)
        frames.append((s.im, s.ground))
    return frames


MOUTH = {"s": "smile", "o": "breath", "a": "open", "m": "flat"}
WORDS = "soaoamoaaomsoaoaomoas"


def talk(q, bg, gr, heat=False, paw=False):
    """One sentence, from closed mouth to closed mouth, so it can be said again and again. A paw
    helps with some of them."""
    frames = []
    count = len(WORDS)
    for f, sound in enumerate(WORDS):
        lift = max(0, min(1, (f - 3) / 3, (12 - f) / 3)) if paw else 0
        pose = {
            "mouth": MOUTH[sound],
            "hb": 1 if f in (3, 4, 8, 9, 14, 15, 18) else 0,
            "lean": -1 if 6 <= f < 10 else 1 if 13 <= f < 17 else 0,
            "perk": 0.15 * math.sin(f / (count - 1) * math.pi) + (0.12 if sound == "a" else 0),
        }
        if f == 11:
            pose["eyes"] = "shut"
        if lift:
            pose["right"] = (17 + round(3 * lift), 4 - round(3 * lift))
        s = scene(q, bg, gr, f, heat, **pose)
        frames.append((s.im, s.ground))
    return frames


def talk_paw(q, bg, gr, heat=False):
    return talk(q, bg, gr, heat, paw=True)


# How they follow each other: "Chat" in README.md
ACTS = {"ponder": begin, "think": think, "found": found, "give_up": give_up, "talk": talk, "talk_paw": talk_paw}


def preview(q, bg, gr, answered=True, heat=False):
    def idle(count):
        return [wide(cell(q, 9 if heat else 0, f, bg, gr), bg, gr) for f in range(count)]

    def act(what):
        return [im for im, _ in what(q, bg, gr, heat)]

    end = act(found) if answered else act(give_up)
    return idle(6) + act(begin) + act(think) + end + act(talk_paw) + act(talk) + idle(8)


def wide(im, bg, gr):
    out = Image.new("RGB", (EDGE, H), bg)
    out.paste(gr, (0, GY, EDGE, H))
    out.paste(im, (0, 0))
    return out


if __name__ == "__main__":
    q, size = MORPHS[0], 6
    dark, light = (BG, GR), ((246, 246, 248), (222, 222, 228))
    rows = [preview(q, *dark), preview(q, *light), preview(q, *dark, answered=False), preview(q, *dark, heat=True)]
    wide_, high = EDGE * size + 8, H * size + 8
    frames = []
    for f in range(max(map(len, rows))):
        sheet = Image.new("RGB", (2 * wide_ - 8, 2 * high - 8), (20, 20, 22))
        for i, row in enumerate(rows):
            sheet.paste(row[min(f, len(row) - 1)].resize((EDGE * size, H * size), 0), (i % 2 * wide_, i // 2 * high))
        frames.append(sheet)
    out = Path(__file__).parent / "gifs" / "chat.gif"
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=100, loop=0)
