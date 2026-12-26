"""Peeko and the robot fish that stands for AI agents, and the bowl that stands for their limits."""
import math
from PIL import Image
from poses import CX, GY, H, W, cell
import wear
import weather

STEEL, STEEL_L, STEEL_D = (168, 178, 202), (222, 228, 242), (104, 114, 146)
FIN, FIN_D = (92, 184, 178), (58, 134, 136)
VISOR, EYE = (56, 64, 116), (150, 240, 228)
WORKING, ASKING, DONE = (150, 240, 228), (255, 164, 70), (140, 226, 120)
BUBBLE, SPARK = (170, 206, 246), (255, 236, 170)
BOWL, BOWL_L, BOWL_D = (92, 132, 204), (150, 184, 238), (62, 92, 156)
TIN, TIN_L, TIN_D = (250, 204, 96), (255, 236, 170), (196, 140, 52)
FOOD, FOOD_L, FOOD_D = (206, 142, 78), (238, 184, 116), (156, 98, 54)
INK = {"L": STEEL_L, "M": STEEL, "D": STEEL_D, "K": VISOR, "E": EYE, "f": FIN, "d": FIN_D, "|": STEEL_D}
EDGE = W + 2  # as far as the edge of the screen, so that nothing is cut off before it
PEEKO_ASIDE = -6
BOWL_ASIDE, BOWL_AT = -9, 36  # leaves room for the bowl and the fish behind it


class Scene(weather.Scene):
    alone = False  # leaves out everything but Peeko

    def __init__(self, q, bg, gr, **pose):
        super().__init__(q, bg, gr, **pose)
        narrow, self.im = self.im, Image.new("RGB", (EDGE, H), bg)
        self.im.paste(gr, (0, GY, EDGE, H))
        self.im.paste(narrow, (0, 0))
        self.ground = [(15 + self.pose["dx"], 38 + self.pose["dx"])]  # what has a shadow
        bare = narrow
        if wear.WORN:  # what it wears hides nothing more: the app draws it above the same picture
            with wear.wearing():
                bare = cell(q, 31, 0, bg, gr, sit=self.pose)
        solid = [[x < W and bare.getpixel((x, y)) != bg for x in range(EDGE)] for y in range(GY)]

        def covered(x, y):
            row, column = solid[y], [solid[j][x] for j in range(GY)]
            return row[x] or any(any(line[max(0, at - 3):at]) and any(line[at + 1:at + 4]) for line, at in ((row, x), (column, y)))

        # What swims behind Peeko does not shine through the gaps in its gills
        self.hidden = {(x, y) for x in range(EDGE) for y in range(GY) if covered(x, y)}

    def dot(self, x, y, c, behind=False):
        x, y = round(x), round(y)
        if Scene.alone or not (0 <= x < EDGE and 0 <= y < GY):
            return
        if not behind or ((x, y) not in self.hidden and self.im.getpixel((x, y)) in self.behind):
            self.im.putpixel((x, y), c)


# Facing right. "o" is the light.
SIDE = [
    [".....ooo...", "......|....", "f...LLLLLL.", "ff.LMMMKKKM", ".ffMMMMKEKM", ".ffMMfMKEKM", "ff.MMffKKKD", "f...DDDDDD."],
    [".....ooo...", "......|....", "....LLLLLL.", ".f.LMMMKKKM", ".ffMMMMKEKM", ".ffMMdMKEKM", ".f.MMddKKKD", "....DDDDDD."],
]
FRONT = ["...ooo...", "....|....", "..LLLLL..", ".LMMMMMM.", "fMKEKEKMf", "fMKEKEKMf", ".MMMMMMD.", "..DDDDD.."]
# The tail fin stands upright and swings
BACK = [
    ["...ooo...", "....|....", "..LLLLL..", ".LMMfMMM.", "fMMffMMMf", "fMMfdMMMf", ".MMffMMD.", "..DfdDD..", "...ff....", "...f....."],
    ["...ooo...", "....|....", "..LLLLL..", ".LMMfMMM.", "fMMMffMMf", "fMMMdfMMf", ".MMMffMD.", "..DDdfD..", "....ff...", ".....f..."],
]
NEAR = ["....ooo....", ".....|.....", "...LLLLL...", "..LMMMMMM..", "f.MKKKKKM.f", "ffMKEKEKMff", "f.MKEKEKM.f", "..MMMMMMD..", "...DDDDD..."]
CLOSE = [
    ".....ooo.....", ".....ooo.....", "......|......", "...LLLLLLL...", "..LMMMMMMMM..", "f.MKKKKKKKM.f", "ffMKEKKKEKMff",
    "ffMKEKKKEKMff", "f.MKKKKKKKM.f", "..MMMMMMMMD..", "...DDDDDDD...",
]
JOY = [*CLOSE[:6], "ffMKEKKKEKMff", "ffMEKEKEKEMff", *CLOSE[8:]]
QUESTION = ["aaa.", "...a", "..a.", ".a..", "....", ".a.."]


def picture(s, rows, x, y, light, mirrored=False, behind=False, eyes=True):
    """x, y: the middle."""
    left, top = round(x) - len(rows[0]) // 2, round(y) - len(rows) // 2
    for j, row in enumerate(rows):
        for i, k in enumerate(row[::-1] if mirrored else row):
            if k == ".":
                continue
            c = light if k == "o" else VISOR if k == "E" and not eyes else INK[k]
            s.dot(left + i, top + j, c, behind)


def fish(s, f, x, y, view, light=WORKING, behind=False, eyes=True):
    """view: left, right, front, back, near, close, joy or hit"""
    if view in ("left", "right"):
        picture(s, SIDE[f // 2 % 2], x, y, light, view == "left", behind, eyes)
    else:
        if view == "hit":  # squashed against the glass
            y += 1
        rows = {"front": FRONT, "back": BACK[f // 2 % 2], "near": NEAR, "close": CLOSE, "joy": JOY, "hit": CLOSE[:6] + CLOSE[7:]}[view]
        picture(s, rows, x, y, light, False, behind, eyes)


def ease(t):
    t = max(0, min(1, t))
    return t * t * (3 - 2 * t)


def between(a, b, t):
    return a + (b - a) * t


def towards(s_x, x):
    return -1 if x < s_x - 5 else 1 if x > s_x + 5 else 0


def bubbles(s, f, trail):
    """What the fish leaves behind rises and disappears."""
    for born, x, y in trail:
        age = f - born
        if 0 < age < 7:
            size = 2 if age < 5 else 1
            s.box(round(x + math.sin(age + born) * 0.8), round(y - age * 0.9), size, size, BUBBLE, True)


def work(q, bg, gr):
    """The fish swims around Peeko twice. Peeko follows it with its eyes."""
    frames, trail = [], []
    for f in range(62):
        come, go = ease(f / 8), (f - 52) / 9
        turn = 2 * 2 * math.pi * max(0, min(1, (f - 7) / 45))
        x, y = CX + 20 * math.cos(turn), 24 + (10 if math.sin(turn) > 0 else 14) * math.sin(turn)
        front = math.sin(turn) > 0
        view = ("left" if front else "right") if -0.95 < math.cos(turn) < 0.86 else "front" if math.cos(turn) > 0 else "back"
        if f < 7:
            x, y, view = between(60, x, come), between(16, y, come), "left"
        elif go > 0:
            x, y, view = between(x, 60, go * go), between(y, 15, go), "right"
        seen = -3 < x < 54
        pose = {
            "look": (towards(CX, x), 1 if front and 7 <= f < 52 else -1 if 7 <= f < 52 else 0) if 2 <= f < 59 else (0, 0),
            "lean": -towards(CX, x) if 7 <= f < 52 else 0,
            "hb": (f // 5) % 2 if 4 < f < 56 else 0,
            "mouth": "smile", "perk": 0.12,
        }
        s = Scene(q, bg, gr, **pose)
        if f % 4 == 0 and seen and f < 50:
            trail.append((f, x + (5 if view == "left" else -5 if view == "right" else 0), y))
        bubbles(s, f, trail)
        fish(s, f, x, y, view, behind=not front and 7 <= f)
        frames.append((s.im, s.ground))
    return frames


def done(q, bg, gr):
    """The fish leaps out, lands on Peeko's head and lights up."""
    frames = []
    for f in range(50):
        sits = 11 <= f < 36
        hop = (0, 2, 3, 2, 0)[f - 20] if 20 <= f < 25 else (0, 1, 2, 1, 0)[f - 28] if 28 <= f < 33 else 0
        pose = {"mouth": "smile", "perk": 0.12, "jump": hop}
        if 2 <= f < 11:
            pose.update(look=(1, -1 if f > 4 else 0), mouth="breath" if f > 5 else "smile")
        if f in (11, 12):
            pose.update(hb=2 if f == 11 else 1, eyes="squeezed", mouth="flat", perk=-0.35)
        if 13 <= f < 18:
            pose.update(look=(0, -1))
        if 18 <= f < 36:
            pose.update(eyes="happy", mouth="open", perk=0.45 if hop else 0.25, hb=0 if hop else (f // 3) % 2)
        if f in (36, 37):
            pose.update(hb=1)
        if 38 <= f < 47:
            pose.update(look=(1, -1), perk=0.2)
        s = Scene(q, bg, gr, **pose)
        rest = s.head - 4
        if f < 11:
            t = f / 11
            x, y, view = between(60, CX, t), between(34, rest, t) - 26 * 4 * t * (1 - t) * 0.7, "left"
        elif sits:
            x, y, view = s.cx, rest, "front"
        else:
            t = (f - 35) / 11
            x, y, view = between(CX, 62, t), between(rest, 20, t) - 12 * 4 * t * (1 - t) * 0.8, "right"
        light = DONE if f >= 13 else WORKING
        if f < 47:
            fish(s, f, x, y, view, light, eyes=f not in (12, 24, 25))
        if 13 <= f < 33:  # sparks fly from the light, twice
            age = (f - 13) % 10
            if age < 6:
                for i in range(7):
                    a = math.pi * (1.08 + 0.14 * i * 0.92) - 0.06
                    d = 4 + age * 2
                    c = (DONE, SPARK)[i % 2]
                    s.dot(x + d * 1.25 * math.cos(a), y - 3 + d * 0.75 * math.sin(a) + age * age * 0.18, c, True)
        frames.append((s.im, s.ground))
    return frames


def ask(q, bg, gr):
    """The fish knocks at the screen from the inside and waits for an answer."""
    knocks = (15, 19, 35, 39)
    frames = []
    for f in range(64):
        aside = round(PEEKO_ASIDE * (ease((f - 2) / 7) if f < 40 else ease((61 - f) / 7)))
        hit = f in knocks
        pose = {"dx": aside, "look": (1, 0), "mouth": "smile", "perk": 0.08}
        if f < 2 or f >= 60:
            pose.update(look=(0, 0))
        if f in (15, 16):
            pose.update(eyes="squeezed", mouth="flat", perk=-0.3, hb=1)
        if 22 <= f < 34:
            pose.update(look=(0, 0), mouth="flat", lean=-1, hb=1 if f % 8 < 4 else 0)
        if 42 <= f < 53:
            pose.update(look=(0, 0), mouth="open" if 44 <= f < 49 else "smile", lean=1, hb=1 if f % 8 < 4 else 0, perk=0.25)
        s = Scene(q, bg, gr, **pose)
        home = 44
        if f < 11:
            t = ease(f / 11)
            x, y, view = between(60, home, t), between(28, 20, t), "left"
        elif f < 54:
            swing = {-2: -1, -1: -2, 0: 1, 1: 0}
            step = next((swing[f - k] for k in knocks if f - k in swing), None)
            x, y = home, 21 + (round(math.sin(f / 4) * 0.8) if step is None else step)
            view = "hit" if hit else "front" if f < 12 else "near" if f == 12 or f == 53 else "close"
        else:
            t = (f - 53) / 7
            x, y, view = between(home, 62, t * t), 20 - 3 * t, "right"
        light = ASKING if f >= 12 and (f // 3) % 2 or hit else WORKING if f < 12 else (170, 104, 52)
        if f < 61:
            fish(s, f, x, y, view, light, eyes=f not in (27, 47))
        if hit:  # rings where it touches the glass
            for side in (-1, 1):
                for d in (0, 1):
                    s.dot(x + side * (5 + d), y - 7 - d, SPARK)
                    s.dot(x + side * (5 + d), y + 7 + d, SPARK)
        if 22 <= f < 34 or 42 <= f < 53:
            rise = max(0, 2 - (f - (22 if f < 40 else 42)))
            for j, row in enumerate(QUESTION):
                for i, k in enumerate(row):
                    if k == "a":
                        s.dot(x - 1 + i, 3 + j + rise, ASKING)
        frames.append((s.im, s.ground))
    return frames


def bowl(s, x, amount, shake=0):
    """x: its middle; amount: pellets in it, 0 to 9"""
    x = round(x) + shake
    if not Scene.alone:
        s.ground.append((x - 5, x + 6))
    heap = [(-3, 0), (0, 0), (3, 0), (-2, 0), (2, 0), (-1, 1), (1, 1), (0, 2), (-3, 1)]
    if amount >= 5:
        s.box(x - 4, GY - 6, 9, 1, FOOD_D)
    for i, (dx, up) in enumerate(heap[:amount]):
        y = GY - 7 - up
        s.box(x + dx - (dx > 0), y, 2, 2, FOOD)
        s.dot(x + dx - (dx > 0), y, FOOD_L)
    s.box(x - 6, GY - 5, 13, 1, BOWL_L)
    s.box(x - 5, GY - 4, 11, 2, BOWL)
    s.box(x + 3, GY - 4, 3, 2, BOWL_D)
    s.box(x - 4, GY - 2, 9, 2, BOWL_D)
    for a, b in ((-1, -4), (0, -3), (1, -4)):  # a small mark, like the bowls of pets have
        s.dot(x + a, GY + b, BOWL_L)


def shoved(f, start=2):
    """Where the bowl is while the fish pushes it in, with three shoves."""
    place = 62
    for i, way in enumerate((10, 9, 7)):
        place -= way * ease((f - start - 5 * i) / 4)
    return place


def shoved_out(f, start):
    """How far the fish has pushed the bowl back towards the edge."""
    return 10 * ease((f - start) / 4) + 10 * ease((f - start - 5) / 4) + 24 * ease((f - start - 10) / 8)


def porter(f, x, leaves, hover):
    """The fish that brings the bowl: pushes it in from the right, waits above it, then dives
    to its left and pushes it out. Returns its place and view; x: the bowl."""
    up, down = ease((f - 18) / 6), ease((f - leaves + 10) / 8)
    if down == 0:
        return between(x + 12, 44, up), between(35, hover, up), "left"
    view = "left" if f < leaves - 3 else "front" if f < leaves - 1 else "right"
    return between(44, x - 12, down), between(hover, 35, down), view


def tin(s, x, y, behind=False):
    """A tin of fish food, held upside down."""
    x, y = round(x), round(y)
    s.box(x, y, 5, 5, TIN, behind)
    s.box(x, y, 1, 5, TIN_L, behind)
    s.box(x + 1, y + 2, 3, 1, FOOD_D, behind)
    s.box(x, y + 5, 5, 1, TIN_D, behind)


def hungry(q, bg, gr):
    """The limit is nearly used up: Peeko eats until a single pellet is left."""
    bites, flight, leaves = (27, 33), 5, 67
    frames = []
    for f in range(leaves + 26):
        aside = round(BOWL_ASIDE * (ease((f - 2) / 11) if f < 40 else ease((leaves + 24 - f) / 10)))
        x = shoved(f) + shoved_out(f, leaves)
        worry = min(ease((f - 44) / 6), ease((leaves + 13 - f) / 8))
        pose = {"dx": aside, "look": (1, 1), "mouth": "smile", "perk": 0.1 - 0.8 * worry}
        if f < 3 or f >= leaves + 24:
            pose.update(look=(0, 0))
        if 19 <= f < 25:
            pose.update(lean=-1)
        if 25 <= f < 38:
            pose.update(hb=1, lean=-1, mouth="breath")
        if 39 <= f < 44:
            pose.update(look=(0, 0), eyes="happy", mouth=("flat", "breath")[f % 2], hb=f % 2)
        if 44 <= f < leaves + 12:
            pose.update(lean=-1, mouth="sad" if 48 <= f < leaves + 6 else "flat", hb=1 if 46 <= f < leaves + 10 else 0, look=(0, 0) if 54 <= f < 60 else (1, 1))
        s = Scene(q, bg, gr, **pose)
        bowl(s, x, 3 - sum(f >= at for at in bites))
        for at, from_x in zip(bites, (2, -1)):
            if 0 <= f - at < flight:
                t = (f - at + 1) / flight
                px, py = round(between(x + from_x, s.cx - 1, t)), round(between(GY - 8, s.head + 7, t) - 4 * t * (1 - t))
                s.box(px, py, 2, 2, FOOD)
                s.dot(px, py, FOOD_L)
        fx, fy, view = porter(f, x, leaves, 17 + math.sin(f / 4) * 0.8)
        fish(s, f, fx, fy, view, ASKING if f >= 44 and (f // 3) % 2 else WORKING)
        frames.append((s.im, s.ground))
    return frames


def fed(q, bg, gr):
    """The limit starts anew: the fish pushes the empty bowl in, Peeko fills it, and both are happy."""
    drops = [32 + 2 * i for i in range(9)]
    fall, joy, leaves = 5, 58, 83
    frames = []
    for f in range(leaves + 26):
        aside = round(BOWL_ASIDE * (ease((f - 2) / 11) if f < 40 else ease((leaves + 24 - f) / 10)))
        x = shoved(f) + shoved_out(f, leaves)
        landed = sum(f >= at + fall for at in drops)
        held = 23 <= f < 57
        # the paw goes behind the back for the tin, lifts it, and puts it away again
        lift = min(ease((f - 24) / 6), ease((56 - f) / 6)) if held else 0
        shake = -1 if drops[0] - 1 <= f <= drops[-1] and f % 2 else 0
        pose = {"dx": aside, "look": (1, 1), "mouth": "smile", "perk": 0.1}
        if f < 3 or f >= leaves + 24:
            pose.update(look=(0, 0))
        if held:
            pose["right"] = (round(between(16, 22, lift)), round(between(3, -3, lift)) + shake)
        if 19 <= f < 23:
            pose.update(look=(1, -1))
        if 31 <= f < 53:
            pose.update(mouth="open", perk=0.3, hb=(f // 2) % 2)
        if joy <= f < 74:
            hop = (0, 2, 3, 2, 0, 0)[(f - joy) % 6] if f < joy + 12 else 0
            pose.update(jump=hop, eyes="happy", look=(0, 0), mouth="open" if f < joy + 12 else "smile", perk=0.5 if hop else 0.3)
        s = Scene(q, bg, gr, **pose)
        bowl(s, x, landed)
        for i, at in enumerate(drops):
            t = (f - at) / fall
            if 0 <= t < 1:
                from_x, from_y, lands = s.cx + 16, s.body, BOWL_AT + (i * 5) % 7 - 3
                s.box(round(between(from_x, lands, t)), round(between(from_y, GY - 8, t) - 10 * t * (1 - t)), 2, 2, FOOD)
        if held and lift > 0:
            paw = (CX + s.pose["dx"] - 11 + pose["right"][0], s.body + s.pose["hb"] + pose["right"][1])
            # slides out from behind the back
            tin(s, paw[0] + 1 - 7 * max(0, 1 - lift / 0.5), paw[1] - 4, behind=lift < 0.5)
            s.box(paw[0], paw[1], 2, 2, q["c"])
            s.box(paw[0], paw[1], 2, 1, q["l"])
        fx, fy, view = porter(f, x, leaves, 15 + math.sin(f / 4) * 0.8)
        if joy - 1 <= f < joy + 14:
            view = "near" if f in (joy - 1, joy + 13) else "joy"
            fy -= (0, 0, 0, 2, 3, 2)[(f - joy) % 6] if joy <= f < joy + 12 else 0  # in turns with Peeko
        fish(s, f, fx, fy, view, DONE if f >= joy - 1 else WORKING)
        if joy <= f < joy + 12:
            age = (f - joy) % 6
            for i in range(6):
                a = math.pi * (1.1 + 0.16 * i)
                s.dot(fx + (6 + age) * math.cos(a), fy - 4 + (3 + age) * math.sin(a), (DONE, SPARK)[i % 2], True)
        frames.append((s.im, s.ground))
    return frames


class Sky:
    """The free space around Peeko while it looks out from the edge."""

    def __init__(self, frame):
        self.im, self.shift, self.ground = frame.copy(), 0, []
        self.free = [[frame.getpixel((x, y))[3] == 0 for x in range(frame.width)] for y in range(frame.height)]

    def dot(self, x, y, c, behind=False):
        x, y = round(x), round(y) + self.shift
        if 0 <= x < self.im.width and 0 <= y < self.im.height and self.free[y][x]:
            self.im.putpixel((x, y), (*c, 255))

    box = weather.Scene.box


# With the mouth Peeko makes about it
HERALDS = {"ask": "o", "done": None, "hungry": "sad", "fed": None}
AMBER = (196, 112, 20)


def heralded(frames, kind):
    """The fish swims in above Peeko while it looks out, shows what is new, and leaves again."""
    out = []
    for f, frame in enumerate(frames):
        s = Sky(frame)
        here = min(ease(f / 8), ease((35 - f) / 8))
        view = "left" if f < 8 else "right" if f > 27 else None
        lit = (f // 3) % 2
        if kind in ("hungry", "fed"):  # carries the bowl through the water
            y = 14 + round(math.sin(f / 4) * 0.8)
            x = between(58, 18, ease(f / 8)) if f < 25 else between(18, 74, (f - 25) / 10)
            s.shift = y + 4 - GY
            bowl(s, x, 1 if kind == "hungry" else 9)
            s.shift = 0
            light = DONE if kind == "fed" else ASKING if lit else (170, 104, 52)
            # It always pushes with its head, so it swims around to the other side first
            over = ease((f - 15) / 7)
            rise = round(5 * math.sin(math.pi * over))
            fish(s, f, x + between(12, -12, over), y - rise, "left" if f < 21 else "right", light)
        elif kind == "ask":
            x, y = between(60, 25, here), 14
            knock = {11: -2, 12: 1, 15: -2, 16: 1}.get(f, 0)
            fish(s, f, x, y + knock, view or ("hit" if knock == 1 else "close"), ASKING if lit or knock == 1 else (170, 104, 52))
            if 13 <= f < 28:
                for dx, c in ((1, AMBER), (0, ASKING)):  # the shadow keeps it readable on a light desktop
                    for j, row in enumerate(QUESTION):
                        for i, k in enumerate(row):
                            if k == "a":
                                s.dot(x - 13 + i + dx, y - 3 + j, c)
        else:
            x, hop = between(60, 25, here), (0, 2, 3, 2, 0, 0)[(f - 9) % 6] if 9 <= f < 27 else 0
            fish(s, f, x, 15 - hop, view or "joy", DONE)
            age = (f - 9) % 6
            if 9 <= f < 27:
                for i in range(6):
                    a = math.pi * (1.1 + 0.16 * i)
                    size = 2 if age < 3 else 1
                    s.box(x + (6 + age) * math.cos(a), 11 - hop + (3 + age) * math.sin(a), size, size, (DONE, ASKING)[i % 2])
        out.append(s.im)
    return out


ACTS = {"work": work, "ask": ask, "done": done, "hungry": hungry, "fed": fed}
