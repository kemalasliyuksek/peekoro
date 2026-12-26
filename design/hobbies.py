"""More that Peeko does to pass the time: painting, a magic hat, a kite, a skipping rope, a ukulele,
cocoa, a Peeko of snow, tag with the robot fish, and a plant that grows from one time to the next."""
import math
import sys
from pathlib import Path
import pastimes
from agents import DONE, WORKING, fish
from pastimes import GLINT, SIDEWAYS, WING, greets
from stage import CX, GY, INK, REACH, SPARK, Story, between, ease, gets_up, path, ring, sits_down

ASIDE = -8  # makes room for something on its left
PULL = [(19, 1), (21, 0), (22, 0), (22, 0), (22, 0), (22, 0), (22, 0), (21, 1), (19, 2), None]
PUSH = [(18, 1), (20, 0), (22, 0), (22, 0), (22, 0), (21, 0), (19, 2), None]
BACK = REACH[::-1]


def meanwhile(story, draw, act, **pose):
    """What stands there while Peeko does something that knows nothing of it."""
    start = len(story.parts)
    act(story, **pose)
    for n in range(start, len(story.parts)):
        now, own, i, t = story.parts[n]
        story.parts[n] = (now, lambda s, i, t, own=own: (draw(s, i, t), own and own(s, i, t)), i, t)


def pulls_in(story, thing, stand):
    """thing(s, x) comes in from the edge, and Peeko goes aside for it."""
    story.add(12, lambda s, i, t: thing(s, between(66, stand, ease(t))), dx=lambda i, t: round(ASIDE * ease(t)), look=(1, 0), right=PULL,
              lean=[0, -1, -1, -1, 1, 1, 1, 1, 0], perk=0.15, hb=lambda i, t: i // 2 % 2)


def pushes_out(story, thing, stand):
    story.add(12, lambda s, i, t: thing(s, between(stand, 68, ease(t))), dx=lambda i, t: round(ASIDE * (1 - ease(t))), look=(1, 0), right=PUSH,
              lean=[0, -1, -2, -2, -1, -1, 0], perk=0.15)


# ---------------------------------------------------------------- painting
FRAME, FRAME_D = (196, 142, 92), (142, 98, 66)
CLOTH, CLOTH_D = (236, 226, 204), (206, 192, 164)
BLUE, GREEN, YELLOW, RED = (84, 156, 226), (112, 196, 120), (250, 204, 96), (232, 92, 98)
PORTRAIT = [
    "bbbbbbbbbbbbbb", "bgbbbbbbbbbbgb", "bbgbccccccbgbb", "bgbccccccccbgb", "bbgceccccecgbb", "bgbceccccecbgb",
    "bbgccmccmccgbb", "bbbcccmmcccbbb", "bbbbddddddbbbb", "bbbbbcwwcbbbbb", "yyyyycwwcyyyyy", "yyyyyyyyyyyyyy",
]  # fmt: skip


def easel(s, x, face=-1.0, blot=False):
    """face: -1 shows its back, 1 the picture, and in between it turns"""
    top = GY - 19
    for a in (-6, 6):
        s.line((x + a * 0.5, top + 12), (x + a, GY - 1), FRAME_D)
    s.line((x, top - 2), (x, top), FRAME_D)
    half = max(1, round(8 * abs(face)))
    ink = {"b": (170, 214, 226), "y": (240, 208, 130), "e": INK, "g": s.q["g"], "c": s.q["c"], "d": s.q["d"], "w": s.q["w"], "m": s.q["m"]}
    for i in range(-half, half):
        u = (i + 0.5) / half  # -1 to 1
        column = min(13, max(0, int((u + 1) * 7)))
        edge = i in (-half, half - 1)
        for j in range(14):
            if j in (0, 13) or edge:
                c = FRAME if j < 13 else FRAME_D
            elif face > 0:
                c = ink[PORTRAIT[j - 1][column]]
                if blot and column in (6, 7) and j in (6, 7):
                    c = BLUE
            else:
                c = FRAME_D if j == 9 else CLOTH_D if j in (1, 12) or i in (1 - half, half - 2) or j == 10 else CLOTH
            s.dot(x + i, top + j, c)
    s.box(x - 8, top + 14, 16, 1, FRAME_D)
    s.shadow(x, 14)


def brush(s, paw, tip, colour, behind=False):
    x, y = s.left + paw[0] + 1, s.body + paw[1] + 1
    s.line((x, y), (x + tip[0], y + tip[1]), FRAME_D, 1, behind)
    s.box(x + tip[0], y + tip[1] - 1, 2, 2, colour, behind)
    s.show_paw(*paw)


def palette(s, x=0, behind=False):
    x, y = s.left - 4 + x, s.body + 2
    s.box(x + 1, y, 6, 1, FRAME, behind)
    s.box(x, y + 1, 8, 2, FRAME, behind)
    s.box(x + 1, y + 3, 6, 1, FRAME_D, behind)
    for a, b, c in ((1, 1, RED), (3, 0, YELLOW), (5, 1, BLUE), (2, 2, GREEN)):
        s.dot(x + a, y + b, c, behind)
    if not behind:
        s.show_paw(2, 4)


def painting(q, bg, gr):
    story, stand = Story(), 44
    here = {"dx": ASIDE}
    nose = lambda s: s.box(s.cx - 1, s.head + 6, 2, 2, BLUE)  # noqa: E731
    story.add(2)
    pulls_in(story, easel, stand)
    meanwhile(story, lambda s, i, t: easel(s, stand), lambda st, **p: st.add(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0], **p), **here)
    left = {"left": (2, 4)}

    def paints(count, colour, face="flat", **more):
        spots = [(20, -2), (21, -4), (21, -1), (20, 1), (21, 0), (20, -3)]
        at = lambda i: spots[i // 2 % 6]  # noqa: E731

        def draw(s, i, t):
            tip = (6, -2 + i % 2)
            brush(s, at(i), tip, colour)
            easel(s, stand)
            palette(s)

        story.add(count, draw, right=lambda i, t: at(i), look=(1, 0), mouth=face, lean=lambda i, t: (0, 0, -1, -1)[i // 3 % 4], hb=lambda i, t: i // 4 % 2, perk=0.1, **left, **here, **more)

    def dips(old, colour):
        way = [(14, 1), (7, 2), (5, 2), (12, 1)]
        story.add(4, lambda s, i, t: (easel(s, stand), palette(s), brush(s, way[i], (-3, 0), colour if i > 1 else old)), right=way, look=(-1, 1), lean=1, **left, **here)

    tools = [(14, 3), (17, 2), (19, 0)]

    def handles(order, colour, wet=None):
        """Brush and palette come from behind its back, or go there."""
        def draw(s, i, t):
            k = order[i]
            wet and nose(s)
            easel(s, stand)
            palette(s, (6, 3, 1)[k], k < 2)
            brush(s, tools[k], ((2, -1), (4, -1), (6, -2))[k], colour, k < 1)

        story.add(3, draw, right=[tools[k] for k in order], left=[((4, 4), (3, 4), (2, 4))[k] for k in order], look=(0, 1), lean=[0, 1, 0], perk=0.1, **here)

    handles((0, 1, 2), CLOTH)
    paints(12, BLUE)
    # takes its measure, with one eye
    story.add(9, lambda s, i, t: (easel(s, stand), palette(s), brush(s, (19, -3), (1, -7), BLUE)), right=(19, -3), eyes=["shut"] + ["one"] * 8, look=(0, 0), mouth="flat", lean=[0, 1, 1, 1, 1, -1, -1, -1, -1], **left, **here)
    dips(BLUE, RED)
    paints(10, RED, "smile")
    dips(RED, BLUE)
    paints(8, BLUE)
    # thinks, and forgets what it holds
    story.add(7, lambda s, i, t: (easel(s, stand), palette(s), i and nose(s), brush(s, (14, 0), (-3, -3), BLUE)), right=(14, 0), look=(1, -1), mouth="flat", hb=lambda i, t: i // 3 % 2, lean=-1, **left, **here)
    paints(6, BLUE, "smile")
    n = len(story.parts)
    for k in range(n - 6, n):
        now, own, i, t = story.parts[k]
        story.parts[k] = (now, lambda s, i, t, own=own: (nose(s), own(s, i, t)), i, t)
    handles((2, 1, 0), BLUE, True)
    # turns it round
    story.add(3, lambda s, i, t: (nose(s), easel(s, stand), s.show_paw((20, 21, 22)[i], 0)), right=[(20, 0), (21, 0), (22, 0)], look=(1, 0), perk=0.2, **here)
    story.add(7, lambda s, i, t: (nose(s), easel(s, stand, between(-1, 1, ease(t))), s.show_paw(22, -i % 2)), right=(22, 0), look=(1, 0), lean=-1, perk=0.3, **here)
    shown = lambda s, i, t: (nose(s), easel(s, stand, 1))  # noqa: E731
    story.add(12, shown, eyes="happy", mouth="open", hb=lambda i, t: i // 2 % 2, perk=0.35, right=[(20, 1), (21, 0)], **here)
    story.add(7, shown, look=(1, 0), mouth="flat", lean=-1, **here)
    story.add(4, shown, eyes=["shut", "wide", "wide", "wide"], mouth="breath", perk=0.6, **here)
    story.add(5, shown, look=(0, 1), mouth="flat", hb=1, perk=0, **here)
    # so the picture gets one too
    story.add(2, lambda s, i, t: (nose(s), easel(s, stand, 1), brush(s, ((14, 3), (16, 2))[i], ((2, -1), (4, -1))[i], BLUE, i < 1)), right=[(14, 3), (16, 2)], look=(1, 0), lean=1, **here)
    dab = [(17, 1), (20, -1), (21, -2), (21, -2), (20, 0)]
    story.add(5, lambda s, i, t: (nose(s), easel(s, stand, 1, i > 1), brush(s, dab[i], (4 + 6 * (0 < i < 4), -3 * (i > 0)), BLUE)), right=dab, look=(1, 0), lean=[0, -1, -2, -2, -1], **here)
    story.add(2, lambda s, i, t: (nose(s), easel(s, stand, 1, True), brush(s, ((16, 2), (14, 3))[i], ((4, -1), (2, -1))[i], BLUE, i > 0)), right=[(16, 2), (14, 3)], look=(1, 0), lean=1, **here)
    twins = lambda s, i, t: (nose(s), easel(s, stand, 1, True))  # noqa: E731
    story.add(12, twins, eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.35, **here)
    wipe = [(16, 1), (12, -2), (10, -2), (12, -2), (16, 1)]
    story.add(5, lambda s, i, t: ((i < 2 and nose(s)), easel(s, stand, 1, True), 0 < i < 4 and s.show_paw(*wipe[i])), right=wipe, eyes=["open", "shut", "shut", "shut", "open"], mouth="flat", **here)
    pushes_out(story, lambda s, x: easel(s, x, 1, True), stand)
    story.add(3)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- magic hat
FELT = {"k": (92, 78, 140), "l": (136, 120, 188), "d": (62, 52, 100), "r": (232, 92, 98)}
HAT = ["...lkkkkkkkd...", "...lkkkkkkkd...", "...lkkkkkkkd...", "...lkkkkkkkd...", "...lkkkkkkkd...", "...rrrrrrrrr...", "...rrrrrrrrr...", "llkkkkkkkkkkkdd", ".ddddddddddddd."]
ON_ITS_SIDE = ["".join(row[x] for row in reversed(HAT)) for x in range(15)]
SCARF = [RED, YELLOW, GREEN, BLUE, (190, 130, 220)]


def hat(s, x, y, open_=False, behind=False):
    """open_: it stands on its head, or None: it lies on its side"""
    s.sprite(ON_ITS_SIDE if open_ is None else HAT, x, y, FELT, upside=bool(open_), behind=behind)
    if open_:
        s.box(x - 5, y - 4, 11, 1, INK)


def rod(s, paw, tip, behind=False):
    x, y = s.left + paw[0] + 1, s.body + paw[1] + 1
    s.line((x, y), (x + tip[0], y + tip[1]), (168, 150, 214), 1, behind)
    s.box(round(x + tip[0]), round(y + tip[1]) - 1, 2, 2, YELLOW, behind)
    s.show_paw(*paw)


def sparkles(s, x, y, i, count=6, wide=1.4):
    for n in range(count):
        a = math.pi * (n + 0.5) / count
        d = 2 + i * 1.7
        s.dot(x + d * wide * math.cos(a), y - d * math.sin(a) + i * i * 0.12, (SPARK, YELLOW, GLINT)[n % 3] if i < 5 else YELLOW)


def magic(q, bg, gr):
    story, stand, low = Story(), 45, GY - 5
    here = {"dx": ASIDE}
    story.add(2)
    story.add(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0])
    out = [(16, 3), (19, 1), (21, -2), (21, -3)]
    held = lambda way: lambda s, i, t: (hat(s, s.left + way[min(i, len(way) - 1)][0] + 8, s.body + way[min(i, len(way) - 1)][1], behind=len(way) > 1 and i < 1), s.show_paw(*way[min(i, len(way) - 1)]))  # noqa: E731
    story.add(4, held(out), right=out, look=(1, 0), perk=0.2, dx=[-1, -3, -5, -7])
    story.add(7, held([(21, -3)]), right=(21, -3), eyes="happy", mouth="open", perk=0.3, hb=lambda i, t: i // 2 % 2, **here)
    # over it goes, so that it stands open
    story.add(5, lambda s, i, t: hat(s, between(s.left + 29, stand, t), (29, 24, 24, 30, low)[i], (False, None, True, True, True)[i]), right=[(21, -3), (21, -4), (20, -2), (19, 1), None], look=(1, 0), **here)
    there = lambda s, i=0, t=0: (hat(s, stand, low, True), s.shadow(stand, 11))  # noqa: E731
    story.add(4, there, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0], **here)

    def taps(face="flat"):
        way = [(19, 0), (20, -3), (20, -3), (21, 0), (20, -3), (21, 0), (21, 0)]
        tips = [(5, -4), (6, -6), (6, -6), (8, -2), (6, -6), (8, -2), (8, -2)]
        story.add(7, lambda s, i, t: (there(s), rod(s, way[i], tips[i])), right=way, look=(1, 0), mouth=face, lean=[0, 0, 0, -1, 0, -1, -1], perk=0.2, **here)

    def wands(order, extra=None, **pose):
        spots, tips = [(14, 3), (17, 2), (19, 1)], [(2, -1), (4, -2), (5, -3)]
        story.add(3, lambda s, i, t: (there(s), extra and extra(s, i), rod(s, spots[order[i]], tips[order[i]], order[i] < 1)), right=[spots[k] for k in order], look=(1, 0), **here, **pose)

    wands((0, 1, 2))
    taps()
    story.add(4, lambda s, i, t: (there(s), rod(s, (20, 1), (5, -4)), sparkles(s, stand, low - 6, i, 4)), right=(20, 1), look=(1, 0), mouth="breath", perk=0.4, **here)
    story.add(8, lambda s, i, t: (there(s), rod(s, (19, 2), (5, -3))), right=(19, 2), look=(1, 1), mouth="flat", lean=[-1, -2, -2, -2, -2, -2, -1, 0], hb=1, perk=0, **here)
    story.add(3, lambda s, i, t: (there(s), rod(s, (19, 2), (5, -3))), right=(19, 2), eyes=["shut", "open", "open"], mouth="flat", **here)
    taps("smile")
    peeps = lambda s, i: s.box(stand - 1 + (i // 2 % 2), low - 6 - min(i, 4), 3, 2 + min(i, 4), SCARF[0])  # noqa: E731
    story.add(4, lambda s, i, t: (there(s), rod(s, (20, 1), (5, -4)), sparkles(s, stand, low - 6, i, 8), peeps(s, i)), right=(20, 1), look=(1, 0), eyes="wide", mouth="breath", perk=0.6, **here)
    wands((2, 1, 0), lambda s, i: peeps(s, i + 4), mouth="open", perk=0.4)

    def chain(s, drawn, paw, first=0.0, last=1.0):
        """The scarves, knotted to each other: out of the hat (0), through the paw (a half) and down to
        the floor (1). first, last: the part of it that there is"""
        x, y = s.left + paw[0] + 1, s.body + paw[1] + 1
        rises = [(between(stand, x, u / 6), between(low - 5, y, u / 6) - 3.5 * math.sin(math.pi * u / 6)) for u in range(7)]
        falls = [(x, y), (x - 1, y + 2), (x + 1, y + 5), (x - 1, GY - 2), (x + 3, GY - 2), (x - 2, GY - 1), (x + 4, GY - 1), (x, GY - 3)]
        for k in range(round(60 * first), round(60 * last) + 1):
            a, b = path(rises, k / 30) if k <= 30 else path(falls, (k - 30) / 30)
            n = k + 120 - round(drawn * 5)
            s.box(a, min(GY - 2, b), 2, 2, tuple(round(u * 0.8) for u in SCARF[n // 9 % 5]) if n % 9 == 0 else SCARF[n // 9 % 5])

    grab = lambda i: [(21, -1), (20, -3), (18, -4), (17, -3)][i % 4]  # noqa: E731
    reach = [(18, 1), (21, 0), (22, -1), (22, -1)]
    story.add(4, lambda s, i, t: (there(s), chain(s, 0, (22, -1), 0, (0.12, 0.25, 0.4, 0.5)[i]), s.show_paw(*reach[i])), right=reach, look=(1, 0), mouth="open", lean=-1, perk=0.3, **here)
    story.add(20, lambda s, i, t: (there(s), chain(s, i, grab(i), 0, 0.5 + min(0.5, (i + 1) / 14)), s.show_paw(*grab(i))), right=lambda i, t: grab(i), look=(1, 0), mouth=lambda i, t: "open" if i < 12 else "flat",
              eyes=lambda i, t: "open" if i < 14 else "squeezed", lean=lambda i, t: (0, 0, 1, 1)[i % 4], perk=0.25, hb=lambda i, t: i // 2 % 2, **here)
    # the last one comes out with a jerk
    story.add(4, lambda s, i, t: (there(s), chain(s, 20 + i, (17, -1), (0.12, 0.25, 0.38, 0.5)[i]), s.show_paw(17, -1)), right=(17, -1), eyes=["squeezed", "wide", "open", "open"], mouth="breath", lean=[2, 2, 1, 0], perk=0.3, **here)
    # crumples them up between its paws, and they are something else
    story.add(3, lambda s, i, t: (there(s), chain(s, 24, (17, 0), 0.5, (1, 0.85, 0.7)[i]), s.show_paw(17, 0)), right=(17, 0), look=(0, 1), **here)
    hold = {"left": (4, 2), "right": (15, 2)}

    def crumpled(s, i, t):
        there(s)
        r = (4, 3.4, 3, 2.6, 2.6, 2.6)[i]
        for b in range(-4, 5):
            for a in range(-5, 6):
                if math.hypot(a * 0.8, b) < r:
                    s.dot(s.cx + a, s.body + 3 + b, SCARF[(a + b * 2 + 20 + i) // 3 % 5])
        s.show_paw(5, 2)
        s.show_paw(14, 2)

    story.add(6, crumpled, look=(0, 1), mouth="flat", eyes=["open"] * 3 + ["squeezed"] * 3, lean=[0, 0, 1, -1, 1, 0], **here, **hold)
    fly = [(CX + ASIDE, 34), (22, 20), (34, 10), (44, 14), (62, 5)]
    story.add(18, lambda s, i, t: (there(s), sparkles(s, s.cx, s.body + 1, i, 6) if i < 6 else None, s.sprite(SIDEWAYS[i % 4], *path(fly, t), WING)),
              left=[(-1, 1), (-2, 0), (-2, 0), (0, 2), None], right=[(20, 1), (21, 0), (21, 0), (19, 2), None], look=lambda i, t: (0, 0) if i < 4 else (1, -1), eyes=["wide"] * 5 + ["open"], mouth=["breath"] * 4 + ["open"], perk=0.45, **here)
    # takes the hat and puts it on: it is far too large
    story.add(3, there, right=[(20, 1), (22, 3), (23, 4)], look=(1, 1), lean=-1, **here)
    lift = [(43, 30), (40, 20), (32, 11), (23, 8)]
    story.add(4, lambda s, i, t: hat(s, *lift[i], (True, None, False, False)[i]), right=[(23, 0), (22, -4), (20, -5), (18, -4)], look=[(1, 0), (1, 0), (1, -1), (0, -1)], perk=0.1, dx=[-8, -7, -5, -4])
    wears = lambda s, y: hat(s, s.cx, s.head - 4 + y)  # noqa: E731
    story.add(3, lambda s, i, t: wears(s, (-2, 2, 7)[i]), dx=[-3, -2, 0], eyes=["open", "shut", "shut"], hb=[0, 1, 2], perk=-0.2, mouth="flat")
    story.add(8, lambda s, i, t: wears(s, 7), eyes="shut", mouth="flat", hb=1, lean=lambda i, t: (0, 0, 1, 1, 0, 0, -1, -1)[i], perk=-0.1)
    story.add(4, lambda s, i, t: (wears(s, (7, 5, 2, 0)[i]), s.show_paw(17, (-4, -6, -8, -7)[i])), right=[(17, -4), (17, -6), (17, -7), (18, -6)], eyes=["shut", "shut", "open", "open"], mouth=["flat", "flat", "smile", "smile"], hb=0)
    story.add(10, lambda s, i, t: (wears(s, 0), sparkles(s, s.cx, 14, i, 8) if i < 7 else None), eyes="happy", mouth="open", hb=lambda i, t: i // 2 % 2, perk=0.3, left=lambda i, t: ((-1, 1), (-2, 0))[i // 2 % 2], right=lambda i, t: ((20, 1), (21, 0))[i // 2 % 2])
    away = [(26, 13), (36, 11), (43, 20), (43, 30), (38, 35)]
    story.add(5, lambda s, i, t: (s.sprite(HAT, *away[i], FELT, behind=i == 4), s.show_paw((17, 20, 21, 21, 17)[i], (-6, -6, -3, 0, 2)[i])), right=[(17, -6), (20, -6), (21, -3), (21, 0), (17, 2)], look=(1, 0))
    story.add(4, right=BACK, look=(1, 0), lean=[0, 1, 1, 0])
    story.add(3)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- kite
SAIL, SAIL_L, SAIL_D = (240, 104, 92), (250, 204, 96), (92, 152, 220)
STRING = (150, 156, 176)
WIND = (150, 196, 232)


def kite(s, x, y, tilt, i, size=1.0, behind=False):
    """tilt: how far it leans to the right, in radians"""
    cos, sin = math.cos(tilt), math.sin(tilt)
    turn = lambda a, b: (x + a * cos - b * sin, y + a * sin + b * cos)  # noqa: E731
    last = turn(0, 7 * size)
    for n in range(1, 10):  # the tail, with bows
        a, b = last[0] + n * 0.35 * size + math.sin(i * 0.9 - n * 0.8) * 1.2, last[1] + n * 1.1 * size
        s.dot(a, b, STRING, behind)
        if n % 3 == 0:
            s.box(a - 1, b, 3, 1, (SAIL_L, SAIL, SAIL_D)[n // 3 % 3], behind)
    for b in range(-9, 10):
        for a in range(-7, 8):
            u, v = (a * cos + b * sin) / size, (-a * sin + b * cos) / size
            wide = 4.8 * (1 - max(0, -v - 1) / 5) if v < -1 else 4.8 * (1 - (v + 1) / 8)
            if -6 <= v <= 7 and abs(u) <= wide:
                s.dot(x + a, y + b, (SAIL if (u < 0) == (v < -1) else SAIL_L) if min(abs(u), abs(v + 1)) > 0.5 else SAIL_D, behind)


def tied(s, x, y, paw, slack=2.0):
    a, b = s.left + paw[0] + 1, s.body + paw[1] + 1
    for n in range(41):
        u = n / 40
        s.dot(between(a, x, u), between(b, y, u) + slack * 4 * u * (1 - u), STRING)
    s.show_paw(*paw)


def gusts(s, now, stop=None):
    """now: frames since it began to blow. After stop nothing new comes, and what is there blows on."""
    far = lambda f: 3 * f + 1.5 * max(0, f - 35)  # noqa: E731
    for n, (y, long) in enumerate(((5, 6), (13, 9), (27, 7), (36, 5))):
        way = lambda f: far(f) * (1 + n % 2 * 0.2) - n * 19  # noqa: B023, E731
        lap, x = divmod(way(now), 74)
        if lap < 0 or stop is not None and lap > way(stop) // 74:
            continue
        for k in range(long):
            if x - 8 + k > 1:
                s.dot(x - 8 + k, y + (1 if k in (0, 1) else 0), WIND, True)


def flying_kite(q, bg, gr):
    story = Story()
    here = {"dx": -7}

    def windy(draw, stop=None):
        start = len(story.parts) - 10  # it begins to blow with the tenth frame
        return lambda s, i, t: (gusts(s, start + i, stop), draw(s, i, t))

    story.add(2)
    story.add(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0])
    out = [(16, 2), (19, 0), (21, -2), (21, -2)]
    story.add(4, lambda s, i, t: (kite(s, s.left + out[i][0] + 6, s.body + out[i][1] - 3, 0.3, i, (0.6, 0.8, 1, 1)[i], i < 1), s.show_paw(*out[i])), right=out, look=(1, 0), dx=[-1, -3, -5, -7], perk=0.2)
    story.add(5, windy(lambda s, i, t: (kite(s, s.left + 27, s.body - 5, 0.3 + 0.1 * (i % 2), i), s.show_paw(21, -2))), right=(21, -2), look=(1, -1), mouth=["smile", "smile", "open", "open", "open"], hb=[0, 0, 1, 2, 2], **here)
    up = [(35, 27), (41, 22), (38, 14), (44, 9)]
    hand = (20, -2)
    story.add(10, windy(lambda s, i, t: (kite(s, *path(up, t), 0.5 - 0.3 * t, i), tied(s, *path(up, t), hand, 1))), right=hand, look=(1, -1), mouth="open", perk=0.4, jump=[2, 2, 1, 0], **here)

    def sways(i):
        return 43 + 3 * math.sin(i * 0.45), 10 + 2 * math.sin(i * 0.9)

    tug = lambda i: (20, -2 + round(math.sin(i * 0.9)))  # noqa: E731
    story.add(20, windy(lambda s, i, t: (kite(s, *sways(i), 0.2 + 0.25 * math.cos(i * 0.45), i), tied(s, *sways(i), tug(i)))), right=lambda i, t: tug(i), look=(1, -1), eyes=lambda i, t: "happy" if 9 < i < 17 else "open",
              mouth=lambda i, t: "open" if i > 9 else "smile", lean=lambda i, t: round(math.sin(i * 0.45)), hb=lambda i, t: i // 5 % 2, perk=0.25, **here)
    # the wind is stronger than Peeko
    start = sways(20)
    tight = (21, -4)
    story.add(5, windy(lambda s, i, t: (kite(s, start[0] + i, start[1] - i * 0.3, 0.5, i), tied(s, start[0] + i, start[1] - i * 0.3, tight, 0))), right=tight, look=(1, -1), eyes=["open", "open", "wide", "wide", "wide"], mouth="breath", perk=[0.2, 0.3, 0.5, 0.6, 0.6], lean=-1, dx=[-7, -6, -5, -4, -4], jump=[0, 0, 0, 1, 2], hb=0)
    height = lambda t: round(1 + 6 * math.sin(math.pi * t) ** 0.7)  # noqa: E731
    swing = lambda i: round(1.6 * math.sin(i * 0.7))  # noqa: E731
    top = start[0] + 4, start[1] - 1.2

    def hangs(s, i, t):
        x, y = min(47, top[0]) + 0.6 * swing(i), top[1] - 0.5
        kite(s, x, y, 0.5 + 0.15 * math.sin(i), i)
        tied(s, x, y, tight, 0)

    story.add(20, windy(hangs), right=tight, left=lambda i, t: ((-2, 1), (-3, 0), (-2, 2), (-1, 3))[i // 2 % 4], jump=lambda i, t: height(0.06 + 0.88 * t), eyes="wide", mouth=lambda i, t: "breath" if i < 9 else "open", look=(0, 1), perk=lambda i, t: 0.5 if t < 0.5 else 0.75, lean=lambda i, t: swing(i), dx=lambda i, t: -4 + swing(i))
    calm = lambda i: (between(47, 43, min(1, i / 8)), between(top[1], 10, min(1, i / 8)))  # noqa: E731
    story.add(3, windy(lambda s, i, t: (kite(s, *calm(i), 0.3, i), tied(s, *calm(i), (20, -1), 1)), 58), right=(20, -1), eyes="squeezed", mouth="flat", hb=[3, 2, 1], perk=[-0.5, -0.3, 0], dx=-4)
    story.add(5, windy(lambda s, i, t: (kite(s, *calm(i + 3), 0.2, i), tied(s, *calm(i + 3), (20, -1))), 58), right=(20, -1), look=(0, 1), eyes=["wide", "wide", "shut", "open", "open"], mouth="breath", dx=-5)
    story.add(11, windy(lambda s, i, t: (kite(s, *calm(i + 8), 0.2, i), tied(s, *calm(i + 8), (20, -1))), 58), right=(20, -1), eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.3, dx=-6)
    # winds it in
    wind = lambda i: ((19, -1), (18, 0), (17, -1), (18, -2))[i % 4]  # noqa: E731
    down = [(43, 10), (45, 16), (41, 23), (36, 27)]
    story.add(12, lambda s, i, t: (kite(s, *path(down, t), 0.2 + 0.2 * t, i), tied(s, *path(down, t), wind(i), 2 * (1 - t))), right=lambda i, t: wind(i), look=(1, 0), mouth="flat", lean=lambda i, t: i // 2 % 2, dx=-7)
    inn = [(20, 0), (19, 1), (16, 3)]
    story.add(3, lambda s, i, t: (kite(s, s.left + inn[i][0] + 5, s.body + inn[i][1] - 3, 0.3, i, (0.9, 0.7, 0.5)[i], i > 1), s.show_paw(*inn[i])), right=inn, look=(1, 0), dx=[-5, -3, -1])
    story.add(4, right=BACK, look=(1, 0), lean=[0, 1, 1, 0])
    story.add(3)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- skipping rope
ROPE, ROPE_D, GRIP = (250, 176, 72), (206, 130, 44), (92, 152, 220)
WIDE_L, WIDE_R = (-3, 1), (22, 1)


def rope(s, angle, left=WIDE_L, right=WIDE_R):
    """angle: 0 above the head, half a turn later under the feet. In front of Peeko on the way down."""
    a, b = (s.left + left[0] + 1, s.body + left[1] + 1), (s.left + right[0] + 1, s.body + right[1] + 1)
    up = math.cos(angle)
    middle = between(GY, 5, (up + 1) / 2)
    behind = math.sin(angle) < -0.05
    for n in range(121):
        u = n / 120
        bow = math.sin(math.pi * u) ** 0.55
        x = between(a[0], b[0], u) + (-1 if u < 0.5 else 1) * 3.5 * math.sin(2 * math.pi * min(u, 1 - u))
        y = between(between(a[1], b[1], u), middle, bow)
        s.dot(x, min(GY, y), ROPE if n // 4 % 2 else ROPE_D, behind)
    for (x, y), side in ((a, -1), (b, 1)):
        s.box(x + side, y - 1, 2 if side > 0 else 1, 3, GRIP)
    s.show_paw(*left)
    s.show_paw(*right)


def skipping(q, bg, gr):
    story = Story()
    hold = {"left": WIDE_L, "right": WIDE_R}
    story.add(2)
    story.add(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0])

    def bundle(s, i, t):
        x, y = s.left + (17, 19, 20)[i] + 3, s.body + 2
        ring(s, x, y, 2.6, ROPE)
        s.box(x - 1, y - 3, 2, 2, GRIP)
        s.show_paw((16, 18, 19)[i], 2)

    story.add(3, bundle, right=[(16, 2), (18, 2), (19, 2)], look=(1, 0), perk=0.15)
    apart = [((13, 3), (18, 2)), ((8, 3), (18, 2)), ((3, 3), (19, 2)), ((-1, 2), (21, 2)), (WIDE_L, WIDE_R)]

    def lets_down(order):
        """The rope unrolls between its paws, or is gathered in."""
        story.add(5, lambda s, i, t: rope(s, math.pi, *apart[order[i]]), look=(0, 1), mouth="flat", left=[apart[k][0] for k in order], right=[apart[k][1] for k in order])

    lets_down((0, 1, 2, 3, 4))

    def skips(times, pace, **face):
        """One turn takes pace frames. It starts and ends on the floor, with the rope behind it."""
        jumps = {10: [2, 1, 0, 0, 0, 0, 0, 0, 1, 3], 8: [3, 1, 0, 0, 0, 0, 1, 3], 6: [3, 1, 0, 0, 1, 3], 5: [3, 1, 0, 1, 3]}[pace]
        for _ in range(times):
            story.add(pace, lambda s, i, t: rope(s, math.pi + 2 * math.pi * (i + 0.5) / pace), jump=jumps, hb=lambda i, t: 1 if jumps[i] == 0 and i % 2 else 0,
                      perk=lambda i, t: 0.4 if jumps[i] > 1 else -0.1 if jumps[i] == 0 else 0.15, **{**hold, "mouth": "smile", **face})

    skips(1, 10, look=(0, 1), mouth="flat")
    skips(2, 8)
    skips(2, 6, mouth="open")
    skips(3, 5, eyes="happy", mouth="open")
    # one too many: it stays on its head
    story.add(2, lambda s, i, t: rope(s, math.pi * (1.35, 1.7)[i]), eyes="happy", mouth="open", **hold)

    def caught(s, i=9, t=0, sag=1.0):
        """sag: 0 above the head, 1 lying on it, with an end in front of its face"""
        a, b = (s.left + 1, s.body + 4), (s.left + 21, s.body + 4)
        top = s.head - 1 - 7 * (1 - sag)
        way = [a, (s.left - 3, s.head + 8), (s.left + 2, top + 1), (s.left + 11, top), (s.left + 19, top + 1), (s.left + 25, s.head + 8), b]
        ends = [(s.left + 2, top + 1), (s.left + 6, top + 4 * sag), (s.left + 10, top + 8 * sag), (s.left + 15, top + 6 * sag), (s.left + 19, top + 1)]
        for points in (way, ends):
            for n in range(121):
                x, y = path(points, n / 120)
                s.dot(x, y, ROPE if n // 5 % 2 else ROPE_D)
        s.show_paw(1, 3)
        s.show_paw(18, 3)

    story.add(3, lambda s, i, t: caught(s, sag=(0.2, 0.5, 0.85)[i]), eyes=["happy", "wide", "squeezed"], mouth=["open", "breath", "wavy"], perk=[0.1, -0.2, -0.5], hb=[0, 1, 2], left=(1, 3), right=(18, 3))
    story.add(4, caught, eyes="squeezed", mouth="wavy", perk=[-0.6, -0.4, -0.3, -0.3], hb=[2, 1, 1, 0], lean=[0, 1, -1, 0])
    story.add(9, caught, eyes=["open"] * 4 + ["shut"] + ["open"] * 4, look=[(0, -1)] * 4 + [(0, 0)] * 5, mouth="flat", perk=-0.15)
    story.add(6, lambda s, i, t: caught(s, sag=(1, 1, 0.9, 0.7, 0.4, 0.1)[i]), lean=[2, -2, 2, -2, 1, 0], eyes="squeezed", mouth="wavy", perk=[0.3, -0.3, 0.3, -0.3, 0, 0])
    story.add(3, lambda s, i, t: rope(s, -math.pi * (0.25, 0.55, 0.85)[i]), mouth="flat", **hold)
    story.add(4, lambda s, i, t: rope(s, math.pi), look=(0, 0), mouth="flat", eyes=["shut", "open", "open", "open"], **hold)
    skips(2, 6, mouth="flat", look=(0, 1))
    skips(4, 5, mouth="open", eyes="happy")
    story.add(3, lambda s, i, t: rope(s, math.pi), hb=[2, 1, 0], perk=[-0.4, 0, 0.2], **hold)
    story.add(8, lambda s, i, t: rope(s, math.pi), eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.3, **hold)
    lets_down((4, 3, 2, 1, 0))
    story.add(3, lambda s, i, t: bundle(s, 2 - i, t), right=[(19, 2), (18, 2), (16, 2)], look=(1, 0))
    story.add(4, right=BACK, look=(1, 0), lean=[0, 1, 1, 0])
    story.add(3)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- ukulele
KOA, KOA_L, KOA_D = (206, 136, 74), (236, 178, 112), (146, 90, 48)
NOTE = [".kk", ".k.", ".k.", "kk.", "kk."]
PAIR = [".kkkk", ".k..k", ".k..k", "kk.kk", "kk.kk"]
SOUR = (168, 172, 62)
TUNE = [(232, 92, 128), (92, 152, 220), (240, 170, 60), (110, 186, 120)]


UKE = [".kkkk..kkk..", "kllook.kook.", "klooookkoook", "koooooIIoook", "koooooIIoook", "kooook.kook.", ".kkkk..kkk.."]


def ukulele(s, x=0, y=0, shake=0, behind=False):
    a, b = s.left - 1 + x, s.body - 1 + y
    for k in range(9):  # the neck rises a little
        s.box(a + 12 + k, b + 3 - k // 4, 1, 2, KOA_D, behind)
    s.box(a + 21, b, 3, 3, KOA, behind)
    s.box(a + 21, b, 3, 1, KOA_L, behind)
    s.sprite(UKE, a + 6, b + 3, {"k": KOA_D, "o": KOA, "l": KOA_L, "I": INK}, behind=behind)
    for k in range(2, 21):
        s.dot(a + k, b + 3 - max(0, k - 12) // 4 + (shake if 3 < k < 11 else 0), GLINT, behind)


def strumming(q, bg, gr):
    story = Story()
    sit = {"down": 3}
    notes = []  # born in frame, where, which way, what

    def music(s, now):
        for born, x, y, way, rows, colour in notes:
            age = now - born
            if colour == SOUR:
                if 0 < age < 9:  # this one falls, and breaks
                    s.sprite(rows, x + way * age, y - 3 + age * age * 0.27, {"k": colour})
                elif 9 <= age < 13:
                    for k in range(4):
                        s.box(x + way * 9 + (k - 1.5) * (age - 7) * 1.3, GY - 2 - (age - 8) % 3 * (k % 2), 1, 1, colour)
            elif age > 0 and (top := y - age * 1.1) > 2:
                if top > 5:
                    s.sprite(rows, x + way * age + 1.4 * math.sin(age / 2.5), top, {"k": colour})
                else:
                    s.box(x + way * age, top, 2, 2, colour)

    def part(count, draw=None, **pose):
        start = len(story.parts)
        story.add(count, lambda s, i, t: (draw and draw(s, i, t), music(s, start + i)), **pose)

    story.add(2)
    sits_down(story)
    part(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0], **sit)
    part(5, lambda s, i, t: (ukulele(s, (13, 10, 7, 4, 1)[i], (2, 2, 1, 1, 0)[i], behind=i < 2), s.show_paw((18, 18, 18, 18, 17)[i], 1)), right=[(18, 2), (18, 2), (18, 2), (18, 1), (17, 1)], look=(0, 1), **sit)
    neck = (17, 1)
    strum = [(6, 0), (6, 2), (6, 3), (6, 1)]

    def plays(count, every, colour=0, **pose):
        start = len(story.parts)
        for n in range(0, count - (6 if count == 24 else 0), every):
            side = 1 if n // every % 2 else -1
            notes.append((start + n, CX + side * 15, 24, side * 0.25, PAIR if n // every % 3 == 2 else NOTE, TUNE[(n // every + colour) % 4]))
        beat = lambda i: strum[(i * 4 // every) % 4]  # noqa: E731
        part(count, lambda s, i, t: (ukulele(s, shake=i % 2), s.show_paw(*beat(i)), s.show_paw(neck[0], neck[1] + (i // every % 2))),
             **{"left": lambda i, t: beat(i), "right": neck, "lean": lambda i, t: 1 if i // every % 2 else -1, "hb": lambda i, t: i * 2 // every % 2, "perk": 0.15,
                "feet": lambda i, t: (0, i * 2 // every % 2), **sit, **pose})

    plays(8, 4, look=(0, 1), mouth="flat")
    plays(24, 4, 2, eyes="happy")

    # a wrong note
    def sour(s, i, t):
        ukulele(s, shake=(0, 1, -1, 1, 0, 0)[i % 6])
        s.show_paw(6, 3)
        s.show_paw(*neck)
        if i < 6:
            for k in range(6 - i // 2):  # the string lashes out
                s.dot(s.left + 15 + k, s.body - k + round(1.5 * math.sin(k + i * 2)), STRING)

    notes.append((len(story.parts), CX + 17, 24, 0.35, PAIR[::-1], SOUR))
    part(6, sour, left=(6, 3), right=neck, eyes="squeezed", mouth="wavy", perk=[-0.7, -0.5, -0.4, -0.3, -0.3, -0.3], hb=[2, 1, 1, 1, 0, 0], lean=[0, 1, -1, 0, 0, 0], **sit)
    part(8, lambda s, i, t: (ukulele(s), s.show_paw(6, 2), s.show_paw(*neck)), left=(6, 2), right=neck, look=[(0, 1)] * 4 + [(0, 0)] * 4, eyes=["open"] * 4 + ["shut"] + ["open"] * 3, mouth="flat", **sit)
    # turns a peg, and listens
    part(6, lambda s, i, t: (ukulele(s), s.show_paw(6, 2), s.show_paw(20, i % 2)), left=(6, 2), right=lambda i, t: (20, i % 2), look=(1, 0), mouth="flat", lean=-1, **sit)
    plays(4, 4, look=(1, -1), mouth="flat", lean=-1)
    plays(27, 3, 1, eyes="happy", mouth="open", perk=0.35)
    part(12, lambda s, i, t: (ukulele(s), s.show_paw(neck[0], neck[1]), s.stars([(s.cx - 17, 15 - i // 4), (s.cx + 17, 13 - i // 4)]) if 1 < i < 10 else None), right=neck, left=lambda i, t: [(3, 1), (-1, 0), (-4, -1), (-6, -2)][i] if i < 4 else (-6, -2 - i // 2 % 2), eyes="happy", mouth="open", perk=lambda i, t: 0.4 + 0.15 * (i // 2 % 2), hb=lambda i, t: -(i // 2 % 2), **sit)
    part(5, lambda s, i, t: (ukulele(s, (1, 4, 7, 10, 13)[i], (0, 1, 1, 2, 2)[i], behind=i > 2), s.show_paw(18, 1)), right=[(17, 1), (18, 1), (18, 2)], look=(1, 1), **sit)
    part(4, right=BACK, look=(1, 0), lean=[0, 1, 1, 0], **sit)
    gets_up(story)
    story.add(2)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- cocoa
MUG, MUG_L, MUG_D = (92, 152, 220), (150, 198, 246), (62, 106, 168)
COCOA, FOAM, FOAM_D = (134, 82, 58), (255, 248, 238), (226, 206, 190)
STEAM = (178, 194, 220)


def mug(s, x, y, full=True, tipped=False, behind=False):
    """x: its middle, y: its rim, from the middle of Peeko and the top of its body"""
    x, y = s.cx + x, s.body + y
    s.box(x + 4, y + 2, 2, 1, MUG_D, behind)
    s.box(x + 5, y + 3, 1, 2, MUG_D, behind)
    s.box(x + 4, y + 5, 2, 1, MUG_D, behind)
    s.box(x - 4, y, 8, 7, MUG, behind)
    s.box(x - 4, y, 1, 7, MUG_L, behind)
    s.box(x + 3, y, 1, 7, MUG_D, behind)
    s.box(x - 3, y + 7, 6, 1, MUG_D, behind)
    if not tipped:
        s.box(x - 3, y, 6, 1, COCOA if full else MUG_D, behind)
        if full:
            s.box(x - 2, y - 1, 2, 1, FOAM, behind)
            s.box(x + 1, y - 1, 2, 1, FOAM_D, behind)
    for a, b in ((-2, 2), (0, 2), (-3, 3), (-2, 3), (-1, 3), (0, 3), (1, 3), (-2, 4), (-1, 4), (0, 4), (-1, 5)):  # a heart
        s.dot(x + a, y + b, FOAM, behind)


def steam(s, i, y, blown=0.0):
    """Comes out beside the cheek: in front of the face it looks like spots. blown: how fast it is blown away"""
    for n in range(3):
        age = (i * (0.7 + blown) + n * 3.3) % 10
        x, up = s.cx + 7 + age * (0.7 + 1.2 * blown), s.body + y - 1 - age * (0.9 - 0.7 * blown) + math.sin(age * 1.3) * 0.7
        if x > s.cx + 8:
            s.box(x, up, 2 if age < 6 else 1, 2 if age < 6 else 1, STEAM)


def moustache(s, share=1.0):
    y = s.head + 6
    for n, (a, b) in enumerate(((-4, 1), (-3, 0), (-3, 1), (-2, 0), (-1, 0), (0, 0), (1, 0), (2, 0), (2, 1), (3, 1))):
        if n >= 10 * (1 - share):
            s.dot(s.cx + a, y + b, FOAM)
            if b and abs(a + 0.5) > 2:
                s.dot(s.cx + a, y + 2, (204, 146, 146))


def cocoa(q, bg, gr):
    story = Story()
    sit = {"down": 3}
    hold = {"left": (4, 2), "right": (15, 2)}

    def holds(s, i=0, y=0, **how):
        mug(s, 0, y - 1, **how)
        s.show_paw(4, y + 2)
        s.show_paw(15, y + 2)

    story.add(2)
    sits_down(story)
    story.add(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0], **sit)
    story.add(5, lambda s, i, t: (mug(s, (9, 12, 9, 6, 3)[i], -1, behind=i < 2), s.show_paw((16, 18, 18, 17, 16)[i], 2)), right=[(16, 3), (18, 2), (18, 2), (17, 2), (16, 2)], left=[None, None, None, (2, 3), (3, 2)], look=(0, 1), **sit)
    story.add(10, lambda s, i, t: (holds(s), steam(s, i, 0)), look=(0, 1), hb=lambda i, t: i // 4 % 2, mouth="smile", perk=0.1, **sit, **hold)
    # far too hot
    lifts = lambda y: {"left": (4, 2 + y), "right": (15, 2 + y)}  # noqa: E731
    story.add(2, lambda s, i, t: (holds(s, y=(-1, -3)[i]), steam(s, i + 10, (-1, -3)[i])), look=(0, 1), mouth="flat", left=[(4, 1), (4, -1)], right=[(15, 1), (15, -1)], **sit)
    story.add(2, lambda s, i, t: holds(s, y=-4, tipped=True), eyes="shut", hb=-1, **lifts(-4), **sit)

    def puffs(s, i, t):
        holds(s, y=0)
        for side in (-1, 1):
            for n in range(3):
                d = i * 1.5 - n * 2
                if 0 < d < 9:
                    s.box(s.cx + side * (12 + d), s.head + 3 - d * 0.6, 2, 2, (186, 200, 222))
        s.box(s.cx - 1, s.head + 9, 2, 1 + (i % 2), s.q["g2"])  # out with the tongue

    story.add(9, puffs, eyes=["wide"] * 4 + ["squeezed"] * 5, mouth="open", perk=[0.8, 0.7, 0.6, 0.5, 0.3, 0.2, 0.1, 0, 0], hb=0, lean=lambda i, t: (0, 1, 0, -1)[i % 4] if i > 3 else 0, heat=lambda i, t: 0.7 * (1 - t), **sit, **hold)
    for n in range(3):  # blows on it
        story.add(2, lambda s, i, t: (holds(s), steam(s, i, 0)), look=(0, 1), mouth="open", hb=0, perk=0.25, **sit, **hold)
        story.add(5, lambda s, i, t: (holds(s), steam(s, i + 2, 0, 1)), look=(0, 1), mouth="breath", hb=1, perk=-0.05, eyes=["shut", "shut", "open", "open", "open"], **sit, **hold)
    story.add(2, lambda s, i, t: holds(s, y=(-1, -3)[i]), look=(0, 1), mouth="flat", left=[(4, 1), (4, -1)], right=[(15, 1), (15, -1)], **sit)
    story.add(10, lambda s, i, t: holds(s, y=-4 - (i // 3 % 2), tipped=True), eyes="happy", hb=-1, perk=lambda i, t: 0.1 + 0.15 * (i // 3 % 2), **lifts(-4), **sit)
    story.add(14, lambda s, i, t: (moustache(s), holds(s)), eyes="happy", mouth="smile", hb=lambda i, t: i // 3 % 2, lean=lambda i, t: (0, 1, 0, -1)[i // 3 % 4], perk=0.3, feet=lambda i, t: (i // 3 % 2, (i // 3 + 1) % 2), **sit, **hold)
    story.add(6, lambda s, i, t: (moustache(s), holds(s)), look=[(0, 0)] * 2 + [(0, 1)] * 4, eyes=["shut", "open", "open", "open", "open", "open"], mouth="flat", perk=0.05, **sit, **hold)
    story.add(6, lambda s, i, t: (moustache(s, 1 - (i + 1) / 5), s.box(s.cx - 3 + i, s.head + 8, 2, 2, s.q["g2"]) if i < 5 else None, holds(s)), look=(0, 1), mouth="flat", perk=0.2, **sit, **hold)
    story.add(8, lambda s, i, t: holds(s), eyes="happy", mouth="open", hb=lambda i, t: i // 2 % 2, perk=0.3, **sit, **hold)
    story.add(9, lambda s, i, t: holds(s, y=-4, tipped=True), eyes="shut", hb=lambda i, t: -1 - (i > 4), **lifts(-4), **sit)
    story.add(5, lambda s, i, t: holds(s, full=False), look=(0, 1), mouth=["breath", "smile"], eyes=["shut", "shut", "open", "open", "open"], **sit, **hold)
    story.add(5, lambda s, i, t: (mug(s, (3, 6, 9, 12, 9)[i], -1, False, behind=i > 2), s.show_paw((16, 17, 18, 18, 16)[i], 2)), right=[(16, 2), (17, 2), (18, 2), (18, 2), (16, 3)], look=(1, 1), **sit)
    story.add(4, right=BACK, look=(1, 0), lean=[0, 1, 1, 0], **sit)
    gets_up(story)
    story.add(2)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- a Peeko of snow
SNOW, SNOW_L, SNOW_D = (204, 220, 244), (226, 238, 253), (146, 176, 218)
TWIG = (150, 104, 72)


def snowball(s, x, y, r):
    for b in range(-6, 7):
        for a in range(-6, 7):
            d = math.hypot(a, b)
            if d <= r:
                s.dot(x + a, min(GY - 1, y + b), SNOW_D if d > r - 0.9 else SNOW_L if a + b < -r * 0.7 else SNOW)


def flakes(s, i, fade=1.0):
    for n in range(round(11 * fade)):
        y = (i * (0.55 + n % 3 * 0.12) + n * 9.7) % 44 - 2
        x = 3 + (n * 17.3) % 49 + 1.5 * math.sin(i * 0.2 + n)
        s.box(x, y, 1 + (n % 3 == 0), 1 + (n % 3 == 0), SNOW_D if n % 2 else SNOW, True) if y < GY - 1 else None


def snow_peeko(s, x, head="shape", twigs=0, face=0, wink=False, melt=0.0):
    """twigs: how many of its six gills it has. melt: 0 to 1"""
    spots = {}

    def put(a, b, c):
        spots[x + a, round(GY - 1 - (GY - 1 - b) * (1 - melt))] = c

    def lump(cy, wide, high, box=2.0):
        for b in range(-8, 9):
            for a in range(-9, 9):
                u, v = (a + 0.5) / wide, b / high
                d = (abs(u) ** box + abs(v) ** box) ** (1 / box)
                if d <= 1 and cy + b < GY:
                    put(a, cy + b, SNOW_D if d > 0.84 else SNOW_L if u + v < -0.5 else SNOW)

    drop = round(melt * 3)
    for n in range(twigs):
        side, k = (-1, 1)[n % 2], n // 2
        if melt > (1, 0.75, 0.55)[k]:  # comes loose
            continue
        for u in range(5):
            put((-8 - u if side < 0 else 7 + u), GY - 15 + k * 3 + drop - round(u * (0.8, 0.25, -0.3)[k]), TWIG)
        put((-11 if side < 0 else 10), GY - 17 + k * 3 + drop - (1 - k), TWIG)
    lump(GY - 4, 5.5, 5)
    if head == "ball":
        lump(GY - 12, 5.2, 5)
    elif head:
        shaped = 1 if head == "shape" else head
        lump(GY - 12, 5.2 + 2.8 * shaped, 5, 2 + 0.8 * shaped)
    if face and melt < 0.72:  # sinks as it is, or it would flicker
        middle = round(GY - 1 - 11 * (1 - melt))
        for a in (-5, 3):
            for u, v in ((-1, 0), (0, 0), (1, 0), (2, 0)) if wink and a > 0 else ((0, 0), (1, 0)) if melt > 0.5 else ((0, 0), (1, 0), (0, -1), (1, -1)):
                spots[x + a + u, middle - 1 + v] = INK
        if face > 1:
            for a, b in ((-1, 0), (0, 0)) if melt > 0.5 else ((-2, 0), (-1, 1), (0, 1), (1, 0)):
                spots[x + a, middle + 1 + b] = INK
    if melt < 0.9:
        for (a, b), c in spots.items():
            s.dot(a, b, c)
    s.shadow(x, 14)


def snowy(q, bg, gr):
    story, stand = Story(), 44
    here = {"dx": ASIDE}
    cold = [0.0]

    def part(count, draw=None, **pose):
        start = len(story.parts)
        story.add(count, lambda s, i, t: (flakes(s, start + i, cold_at(start + i)), draw and draw(s, i, t)), **pose)

    cold_at = lambda f: min(1, f / 12) * max(0, min(1, (cold[0] - f) / 14))  # noqa: E731
    part(8, look=(0, -1), mouth=["smile"] * 3 + ["open"] * 5, perk=0.2, dx=lambda i, t: round(ASIDE * ease(t)))
    part(4, look=(1, 1), hb=[1, 2, 2, 2], right=[(19, 3), (20, 4), (20, 4), (20, 3)], **here)
    # rolls a ball to the edge: it grows on the way
    size = lambda t: 1.4 + 3.8 * t  # noqa: E731
    roll = lambda t: round(-8 + 5 * t)  # noqa: E731
    push = lambda i: (20, 2 - i // 2 % 2)  # noqa: E731
    part(16, lambda s, i, t: (snowball(s, CX + roll(t) + 15 + size(t), GY - size(t), size(t)), s.show_paw(*push(i))), dx=lambda i, t: roll(t), right=lambda i, t: push(i), look=(1, 0), lean=-1, mouth="flat", jump=lambda i, t: i // 2 % 2, perk=0.1)
    ball_at = CX - 3 + 15 + 5.2
    base = lambda x: lambda s, i, t: snow_peeko(s, round(between(ball_at, stand, x(t))), None)  # noqa: E731
    part(5, base(lambda t: t), dx=lambda i, t: round(between(-3, -8, t)), look=(1, 0), mouth="smile")
    done = lambda s, i, t: snow_peeko(s, stand, None)  # noqa: E731
    # the second one goes on top
    part(4, done, look=(0, 1), hb=[1, 2, 2, 1], left=[(5, 4), (7, 5), (7, 5), (7, 4)], right=[(14, 4), (12, 5), (12, 5), (12, 4)], **here)
    part(5, lambda s, i, t: (done(s, i, t), snowball(s, s.cx, s.body + 3, 1.5 + 0.6 * i), s.show_paw(5, 3), s.show_paw(14, 3)), left=(5, 3), right=(14, 3), look=(0, 1), lean=lambda i, t: (1, -1)[i % 2], mouth="flat", **here)
    carry = [(18, 34), (27, 27), (36, 22), (44, 27)]
    part(6, lambda s, i, t: (done(s, i, t), snowball(s, *path(carry, t), 4.6)), left=[(6, 2), (8, 0), None], right=[(15, 1), (20, -2), (22, -4), (23, -4), (23, -3), (22, -2)], look=(1, 0), jump=[0, 1, 2, 2, 1, 0], perk=0.2, **here)
    pat = lambda i: (22, -3 + (i % 2) * 2)  # noqa: E731
    part(8, lambda s, i, t: (snow_peeko(s, stand, max(0.01, min(1, i // 2 / 3))), s.show_paw(*pat(i))), right=lambda i, t: pat(i), look=(1, 0), mouth="flat", lean=-1, **here)
    for n in (3, 6):  # its gills
        part(3, lambda s, i, t: snow_peeko(s, stand, twigs=n - 3), right=REACH[:3], look=(1, 0), lean=[0, 1, 1], **here)
        part(5, lambda s, i, t: (snow_peeko(s, stand, twigs=n - 3 + min(3, i)), s.show_paw((19, 21, 22, 22, 20)[i], (0, -2, -3, -2, 0)[i])), right=[(19, 0), (21, -2), (22, -3), (22, -2), (20, 0)], look=(1, 0), mouth="flat", lean=[0, -1, -1, -1, 0], **here)
    part(9, lambda s, i, t: (snow_peeko(s, stand, twigs=6, face=i // 3), s.show_paw(22, (-2, 0, 0)[i % 3])), right=lambda i, t: (22, (-2, 0, 0)[i % 3]), look=(1, 0), mouth="flat", lean=-1, **here)
    whole = lambda s, i=0, t=0, **how: snow_peeko(s, stand, twigs=6, face=2, **how)  # noqa: E731
    part(11, whole, eyes="happy", mouth="open", hb=lambda i, t: i // 2 % 2, perk=0.35, **here)
    # did it just wink?
    part(7, lambda s, i, t: whole(s, wink=2 <= i < 6), look=(0, 0), mouth="smile", eyes=["shut", "open", "open", "open", "open", "open", "open"], **here)
    part(8, whole, look=(1, 0), eyes=["open", "wide", "wide", "wide", "wide", "wide", "open", "open"], mouth="breath", perk=0.6, lean=-1, **here)
    part(5, whole, look=(0, 0), eyes=["shut", "open", "open", "shut", "open"], mouth="flat", **here)
    cold[0] = len(story.parts) + 2
    greets(part_story := Story(), lambda s, i, t: None, look=(1, 0), mouth="open", **here)
    waves = len(part_story.parts)
    for pose, own, i, t in part_story.parts:
        k = len(story.parts)
        story.parts.append((pose, lambda s, i, t, own=own, k=k: (flakes(s, k, cold_at(k)), own(s, i, t), whole(s, melt=0.35 * ease((k - cold[0] + 2) / waves))), i, t))
    puddle = lambda s, w: (s.box(stand - round(w / 2), GY - 1, round(w), 1, SNOW_D), w > 5 and s.box(stand - round(w / 2) + 2, GY - 1, round(w) - 5, 1, SNOW))  # noqa: E731
    part(12, lambda s, i, t: (whole(s, melt=between(0.35, 0.95, t)), t > 0.4 and puddle(s, 14)), look=(1, 0), mouth="smile", hb=lambda i, t: i // 4 % 2, **here)
    part(9, lambda s, i, t: puddle(s, 14 * (1 - t)) if i < 8 else None, look=(1, 1), dx=lambda i, t: round(ASIDE * (1 - ease(t))), mouth="smile")
    story.add(4, eyes=["shut", "open", "open", "open"])
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- tag
def tag(q, bg, gr):
    story = Story()
    clock = lambda: len(story.parts)  # noqa: E731

    def part(count, way, view, light=WORKING, behind=False, **pose):
        start = clock()

        def draw(s, i, t):
            where = way(i, t) if callable(way) else path(way, t)
            v = view(i, t) if callable(view) else view
            fish(s, start + i, *where, v, light(i) if callable(light) else light, behind(i, t) if callable(behind) else behind, eyes=not (light is DONE and i % 7 == 0))

        story.add(count, draw, **pose)

    story.add(3)
    part(11, [(62, 12), (48, 6), (36, 9), (30, 15)], "left", look=lambda i, t: (1, -1), perk=0.2, hb=lambda i, t: i // 3 % 2)
    # you are it
    part(3, lambda i, t: (29, (17, 16, 14)[i]), "left", DONE, eyes="squeezed", mouth="flat", hb=[2, 1, 1], perk=-0.4)
    part(8, [(30, 14), (38, 9), (48, 14), (64, 24)], "right", look=(1, 0), eyes=["wide"] * 3 + ["open"] * 5, mouth=["breath"] * 3 + ["open"] * 5, perk=0.4)
    far = 14

    def hops(start, end, times):
        count = times * 5
        return count, {"away": lambda i, t: round(between(start, end, (i + 1) / count)), "jump": lambda i, t: (1, 3, 3, 1, 0)[i % 5], "hb": lambda i, t: 1 if i % 5 == 4 else 0, "perk": lambda i, t: (0.1, 0.4, 0.5, 0.2, -0.1)[i % 5],
                       "left": lambda i, t: ((0, 2), (-1, 1), (-1, 1), (0, 2), (1, 4))[i % 5]}

    count, legs = hops(0, far, 3)
    story.add(count, look=(1, 0), mouth="open", lean=-1, right=(20, 1), **legs)
    # looks for it out there, while it comes back behind its back
    back = [(66, 4), (50, 5), (34, 6), (20, 10), (11, 20), (11, 25)]
    story.add(5, away=far, look=(1, 0), mouth="flat", lean=-1, right=(20, -1))
    part(18, back, lambda i, t: "left" if t < 0.75 else "front" if t < 0.88 else "right", away=far, look=(1, 0), mouth="flat", lean=lambda i, t: -1 - (i // 5 % 2), hb=lambda i, t: i // 5 % 2, right=(20, -1), perk=0.1)
    part(5, lambda i, t: ((12, 15, 18, 16, 13)[i], 26), "right", lambda i: DONE if i > 1 else WORKING, away=far, look=(1, 0), mouth="flat", lean=-1, right=(20, -1), perk=0.1)
    part(5, lambda i, t: (12 - i * 0.2, 25), "right", DONE, away=[far, far + 1, far + 1, far, far], eyes="wide", mouth="breath", jump=[2, 4, 3, 1, 0], perk=0.8, look=(-1, 0))
    count, legs = hops(far, 0, 3)
    round_ = [(11, 25), (10, 14), (18, 6), (32, 5), (44, 9), (47, 22)]
    part(count, round_, lambda i, t: "left" if t < 0.2 else "right" if t < 0.85 else "front", look=lambda i, t: (-1, 0) if t < 0.3 else (0, -1) if t < 0.65 else (1, 0), mouth="open", lean=lambda i, t: 1 if t < 0.5 else 0, right=None, **legs)
    # sees it, waits... and has it
    here = (47, 23)
    drift = lambda i, t: (here[0], here[1] + math.sin(i / 2))  # noqa: E731
    part(8, drift, "front", look=[(0, 0)] * 3 + [(-1, 0)] * 5, mouth="smile", eyes=["shut", "open", "open", "open", "open", "open", "open", "open"], perk=0.05)
    part(3, drift, "front", look=(1, 0), hb=[1, 2, 2], mouth="flat", perk=-0.2, lean=1)
    part(4, lambda i, t: (here[0] + (0, 0, 1, 1)[i], here[1] + (0, 1, 1, 0)[i]), "front", lambda i: DONE if i else WORKING, look=(1, 0), dx=[2, 4, 5, 5], jump=[2, 2, 1, 0], right=[(21, -3), (22, -6), (22, -6), (22, -5)], mouth="open", lean=-1, perk=0.5)
    joy = lambda i, t: (here[0], here[1] - (0, 2, 3, 2, 0, 0)[i % 6])  # noqa: E731
    part(14, joy, "front", DONE, eyes="happy", mouth="open", dx=[4, 3, 2, 1, 0], jump=lambda i, t: (0, 1, 2, 1, 0, 0)[(i + 3) % 6], perk=0.35)
    away = [(47, 23), (44, 15), (50, 10), (64, 8)]
    part(9, away, "right", look=(1, 0), mouth="smile", perk=0.2)
    greets(story, look=(1, -1), mouth="open")
    story.add(3, eyes=["shut", "open", "open"])
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- plant
CLAY, CLAY_L, CLAY_D = (214, 122, 82), (240, 160, 116), (164, 86, 58)
EARTH = (110, 74, 58)
LEAF, LEAF_L, STEM = (96, 184, 104), (150, 218, 134), (72, 146, 84)
PETAL, PETAL_L, HEART = (246, 140, 186), (255, 190, 216), (250, 204, 96)
CAN, CAN_L, CAN_D = (112, 156, 214), (164, 200, 244), (74, 110, 168)
WET = (130, 196, 246)
HIGH = [0, 4, 9, 14, 17, 18]  # after each time


def leaf(s, x, y, side, size):
    for k in range(1, round(size) + 1):
        rise = round(k * 0.5)
        thick = 2 if 1 < k < size else 1
        s.box(x + side * k, y - rise, 1, thick, LEAF_L if k > size / 2 else LEAF)


def pot(s, x, high=0.0, bud=0.0, bloom=0.0, i=0, wet=False):
    top = GY - 7
    x = round(x)
    s.box(x - 5, top, 10, 2, CLAY)
    s.box(x - 5, top, 2, 2, CLAY_L)
    s.box(x + 4, top, 1, 2, CLAY_D)
    for j in range(5):
        w = 4 if j < 3 else 3
        s.box(x - w, top + 2 + j, 2 * w, 1, CLAY if j else CLAY_D)
        s.box(x - w, top + 2 + j, 1, 1, CLAY_L)
        s.box(x + w - 1, top + 2 + j, 1, 1, CLAY_D)
    s.box(x - 4, top - 1, 8, 1, tuple(round(c * 0.75) for c in EARTH) if wet else EARTH)
    s.shadow(x, 10)
    bend = lambda k: 0.7 * math.sin(k / 4 + 0.6) * min(1, k / 5) + math.sin(i / 5) * 0.012 * k * k * 0.25  # noqa: E731
    for k in range(round(high)):
        s.box(x + bend(k), top - 2 - k, 2 if high > 11 and k < high / 2 else 1, 1, STEM)
    for n, at in enumerate((3, 6, 10, 13)):
        grown = min(4.4, (high - at + 1.6) * 0.9)
        if grown >= 1:
            leaf(s, round(x + bend(at)) + (1 if n % 2 and high > 11 else 0), top - 2 - at + 1, 1 if n % 2 else -1, grown)
            if at == 3:  # the first two come as a pair
                leaf(s, round(x + bend(at)), top - 2 - at + 1, 1, min(3, grown))
    u, v = round(x + bend(high)), top - 3 - round(high)
    if 0 < bloom < 0.45:  # swells, and splits
        w = 1 if bloom < 0.12 else 2
        s.box(u - w, v - 2, 2 * w + 1, 3, PETAL)
        s.box(u - 1, v + 1, 3, 1, PETAL)
        for k in (-w, 0, w):  # the tips of the petals
            s.box(u + k, v - 3, 1, 2, PETAL_L)
        if bloom > 0.25:
            s.box(u - 1, v - 2, 3, 1, HEART)
    elif bloom > 0:
        for n in range(6):
            a = math.pi * n / 3 + 0.5
            r = 1 + 2 * bloom
            ring(s, u + r * math.cos(a), v + r * math.sin(a), 0.8 + 0.7 * bloom, PETAL, PETAL_L)
        s.box(u - 1, v - 1, 3, 3, HEART)
    elif bud > 0:
        s.box(u - 1, v - 1, 3, 1 + round(2 * bud), PETAL)
        s.dot(u, v - 2, PETAL_L)
        s.box(u - 1, v + 1, 3, 1, LEAF)


def can(s, paw, tip=0.0, behind=False):
    """tip: how far it is tipped over"""
    x, y = s.left + paw[0] + 1, s.body + paw[1] + 1
    fall = round(3 * tip)
    s.box(x + 1, y + 1, 7, 5, CAN, behind)
    s.box(x + 1, y + 1, 7, 1, CAN_L, behind)
    s.box(x + 1, y + 5, 7, 1, CAN_D, behind)
    s.line((x + 8, y + 4), (x + 11, y + fall), CAN_D, 1, behind)
    s.box(x + 11, y - 1 + fall, 1, 3, CAN_L, behind)
    s.line((x + 1, y), (x + 5, y - 2), CAN_D, 1, behind)
    s.line((x + 5, y - 2), (x + 7, y), CAN_D, 1, behind)
    s.show_paw(paw[0], paw[1] - 1)
    return x + 12, y + fall


def visit(n):
    """The n-th time it looks after its plant, 1 to 5"""
    def act(q, bg, gr):
        story, stand = Story(), 45
        here = {"dx": ASIDE}
        before, after = HIGH[n - 1], HIGH[n]
        bud = lambda t: t if n == 4 else 1 if n == 5 else 0  # noqa: E731
        old = lambda s, x=stand, i=0, wet=False: pot(s, x, before, bud(0), 0, i, wet)  # noqa: E731
        new = lambda s, x=stand, i=0: pot(s, x, after, bud(1), 1 if n == 5 else 0, i, True)  # noqa: E731
        story.add(2)
        pulls_in(story, old, stand)
        story.add(4, lambda s, i, t: old(s), right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0], **here)
        over = (19, -8)
        way = [(13, 3), (15, 2), (17, 1), (18, -3), over]
        story.add(5, lambda s, i, t: (old(s), can(s, way[i], behind=i < 2)), right=[(15, 3), (16, 3), *way[2:]], look=(1, 0), perk=0.15, **here)

        def waters(s, i, t):
            old(s, wet=i > 5)
            x, y = can(s, over, min(1, (i + 1) / 3))
            for k in range(4):
                fall = (i * 1.3 + k * 1.7) % 7
                if i > 2 and y + fall < GY - 8:
                    s.dot(x + k % 2 + (fall > 3), y + fall, WET)
                    s.dot(x + k % 2 + (fall > 3), y + fall - 1, WET)

        story.add(12 if n in (1, 5) else 9, waters, right=over, look=(1, 0), lean=-1, mouth="smile", hb=lambda i, t: i // 4 % 2, **here)
        story.add(5, lambda s, i, t: (old(s, wet=True), can(s, way[4 - i], behind=i > 2)), right=[*way[:1:-1], (16, 3), (15, 3)], look=(1, 0), **here)
        # and it waits
        story.add(6, lambda s, i, t: old(s, wet=True), look=(1, 0), mouth="flat", lean=-1, hb=lambda i, t: i // 3 % 2, **here)

        def grows(s, i, t):
            shake = (i % 2) if i < 3 else 0
            u = ease((i - 2) / 7)
            high = between(before, after, u) + (1.5 * math.sin(math.pi * u) if n < 4 else 0)
            pot(s, stand + shake, high, bud(u) if n == 4 else 1 if n == 5 else 0, max(0.01, u) if n == 5 and i > 2 else 0, i, True)

        story.add(11, grows, look=(1, 0) if n < 3 else (1, -1), eyes=["open"] * 3 + ["wide"] * 8, mouth=["flat"] * 3 + ["breath"] * 8, perk=lambda i, t: 0.6 * t, **here)
        if n == 3:  # which of them is taller?
            story.add(9, lambda s, i, t: (new(s, i=i), None), look=(1, -1), mouth="flat", hb=lambda i, t: 0 if i < 2 else -1, lean=-1, eyes=["open"] * 8 + ["shut"], perk=0.3, **here)
        if n == 5:
            story.add(8, lambda s, i, t: (new(s, i=i), sparkles(s, stand, 14, i, 7, 1.0)), eyes="wide", mouth="open", perk=0.6, **here)
        story.add(12, lambda s, i, t: new(s, i=i), eyes="happy", mouth="open", hb=lambda i, t: i % 2 if n == 5 else i // 2 % 2, perk=0.35, jump=lambda i, t: (0, 1, 2, 1)[i % 4] if n == 5 else 0, **here)
        pushes_out(story, new, stand)
        story.add(2)
        return story.play(q, bg, gr)

    return act


def plant(q, bg, gr):
    """All its times, one after the other. In the app they lie apart."""
    return [frame for name in STAGES for frame in ACTS[name](q, bg, gr)]


ACTS = {
    "painting": painting, "magic": magic, "kite": flying_kite, "rope": skipping, "ukulele": strumming,
    "cocoa": cocoa, "snow_peeko": snowy, "tag": tag,
    "sprout": visit(1), "leaves": visit(2), "tall": visit(3), "bud": visit(4), "bloom": visit(5),
}  # fmt: skip
STAGES = ("sprout", "leaves", "tall", "bud", "bloom")


if __name__ == "__main__":
    out = Path(__file__).parent / "gifs"
    every = {**{name: act for name, act in ACTS.items() if name not in STAGES}, "plant": plant}
    for name in sys.argv[1:] or every:
        frames = pastimes.on_both_grounds(every[name])
        frames[0].save(out / f"{name}.gif", save_all=True, append_images=frames[1:], duration=100, loop=0)
        print(name, len(frames))
