"""What Peeko does about the weather: rain, snow, cold and heat."""
import math
import wear
from poses import CX, GY, H, MORPHS, W, cell

DROP, SPLASH, FLAKE = (120, 176, 240), (190, 220, 250), (240, 246, 255)
CANOPY, CANOPY_L, CANOPY_D = (92, 184, 178), (150, 220, 212), (58, 134, 136)
POLE = (150, 110, 84)
SCARF, SCARF_L, SCARF_D = (92, 184, 178), (150, 220, 212), (58, 134, 136)
GLASS, RIM, GLINT = (34, 28, 44), (250, 204, 96), (241, 246, 255)
CLOUD, CLOUD_L, CLOUD_D = (196, 204, 220), (232, 238, 248), (146, 156, 182)
AIR = {DROP, SPLASH, FLAKE}  # what falls past Peeko and must not take clicks


REACH = (21, 0)  # the paw that holds the umbrella, just beside the head
ASIDE = -5  # makes room for the umbrella


class Scene:
    air = True  # draws what falls

    def __init__(self, q, bg, gr, **pose):
        self.pose = {"down": 0, "dx": 0, "hb": 0, "jump": 0, **pose}
        self.im = cell(q, 31, 0, bg, gr, sit=self.pose)
        self.behind = {bg, q["g"], q["g2"]}
        self.cx = CX + self.pose["dx"] - self.pose.get("lean", 0)
        self.head = GY - 21 - self.pose["jump"] + self.pose["hb"]
        self.body = GY - 9 - self.pose["jump"]
        self.paw = CX + self.pose["dx"] - 11 + REACH[0] + 1

    def dot(self, x, y, c, behind=False):
        x, y = round(x), round(y)
        if not (0 <= x < W and 0 <= y < GY) or (c in AIR and not Scene.air):
            return
        # The mouth has the colour of the gills, so the face is left out by its place
        face = abs(x - self.cx) <= 10 and self.head <= y < self.head + 12
        if not behind or (not face and self.im.getpixel((x, y)) in self.behind):
            self.im.putpixel((x, y), c)

    def box(self, x, y, w, h, c, behind=False):
        for j in range(h):
            for i in range(w):
                self.dot(x + i, y + j, c, behind)


def umbrella(s, y, open_):
    """y: tip; open_: 0 folded to 1 open. The pole stands upright in the right paw."""
    x = s.paw
    hand = (x, s.body + s.pose["hb"] + REACH[1])
    s.box(x, y + 2, 1, max(0, hand[1] - y), POLE, behind=True)
    half, deep = 3 + 15 * open_, 10 - 1.5 * open_
    for j in range(round(deep)):
        t = (j + 1) / deep
        w = half * math.sqrt(1 - (1 - t) ** 2)
        for i in range(-round(w), round(w) + 1):
            u = i / max(w, 1)
            c = CANOPY_L if j == 0 or (u < -0.35 and j < 3) else CANOPY_D if abs(abs(u) - 0.36) * w < 0.55 or u > 0.86 else CANOPY
            # scallops along the lower edge
            if j == round(deep) - 1 and open_ > 0.6 and round(i + 18) % 12 in (5, 6, 7):
                continue
            s.dot(x + i, y + 1 + j, c, behind=y + 1 + j >= s.head)
    s.box(x, y - 1, 1, 2, POLE, behind=y >= s.head)
    s.box(hand[0] - 1, hand[1] - 1, 3, 3, MORPHS[0]["c"])
    s.box(hand[0] - 1, hand[1] - 1, 3, 1, MORPHS[0]["l"])
    s.box(hand[0] - 1, hand[1] + 2, 3, 1, MORPHS[0]["d"])


def rain(q, bg, gr):
    frames = []
    for f in range(56):
        opening = min(1, max(0, (f - 12) / 4)) if f < 44 else max(0, 1 - (f - 43) / 4)
        held = 9 <= f < 51
        pose = {"look": (0, -1) if f in range(2, 12) or 24 <= f < 32 else (0, 0), "hb": 0, "mouth": "smile", "perk": 0.1}
        if f in (5, 6):
            pose.update(eyes="squeezed", hb=1, mouth="flat", perk=-0.3)
        if f in range(7, 12):
            pose.update(mouth="flat", perk=-0.1)
        if 13 <= f <= 15:
            pose.update(jump=(1, 2, 1)[f - 13], mouth="open", perk=0.4)
        if 18 <= f < 43:
            pose.update(hb=(f // 4) % 2, eyes="happy" if 34 <= f < 42 else "open", lean=(0, 1, 0, -1)[(f // 5) % 4] if f >= 23 else 0)
        if held:
            pose["right"] = REACH
        elif f in (8, 51):
            pose["right"] = (20, 2)
        # steps aside while it takes the umbrella out, and back again
        pose["dx"] = round(ASIDE * (min(1, max(0, (f - 6) / 6)) if f < 40 else min(1, max(0, (54 - f) / 6))))
        s = Scene(q, bg, gr, **pose)
        x, y = s.paw, 4 - s.pose["jump"] + {9: 18, 10: 11, 11: 5, 12: 1, 48: 3, 49: 9, 50: 17}.get(f, 0)  # comes up from behind the head
        # few drops at first, then a shower that thins out again
        thick = 0 if f > 50 else min(16, 1 + f // 2) if f < 38 else max(0, 16 - (f - 38) * 2)
        for i in range(thick):
            a = (i * 17 + 5) % W
            b = (f * 3 + i * 13) % (GY + 6) - 4
            if f < 8 and b > f * 6:
                continue
            under = abs(a - x) <= 3 + 15 * opening
            if under and held and opening > 0.5:
                edge = y + 9 - 8 * math.sqrt(max(0, 1 - ((a - x) / 18) ** 2))
                if b > edge - 3:
                    if b < edge + 3:
                        s.dot(a - 1, edge - 1, SPLASH)
                        s.dot(a + 1, edge - 1, SPLASH)
                    continue
            if b >= GY - 3:
                s.dot(a - 1, GY - 1, SPLASH, True)
                s.dot(a + 1, GY - 1, SPLASH, True)
            else:
                s.box(a, b, 1, 3, DROP, behind=True)
        if 3 <= f <= 5:  # the first one lands on the nose
            s.box(s.cx - 1, (6, 14, 24)[f - 3], 1, 3, DROP)
        if f == 6:
            for a, b in ((-3, 4), (2, 4), (-1, 2)):
                s.dot(s.cx + a, s.head + b, SPLASH)
        if held:
            umbrella(s, y, opening)
        frames.append((s.im, s.pose["dx"]))
    return frames


def snow(q, bg, gr):
    frames = []
    for f in range(60):
        pose = {"look": (0, -1) if 3 <= f < 24 else (0, 0), "perk": 0.1, "mouth": "smile", "hb": (f // 6) % 2 if 3 < f < 40 else 0}
        if 6 <= f < 24:
            pose["mouth"] = "open" if f % 12 < 8 else "smile"
        landed = 26 <= f < 36
        if landed:
            pose.update(look=(0, 1), mouth="breath", hb=0)
        if 34 <= f < 38:
            pose.update(eyes="squeezed", mouth="flat", perk=-0.2 - 0.1 * (f - 34), hb=0)
        if f in (38, 39):
            pose.update(eyes="squeezed", mouth="open", perk=0.6, jump=1 if f == 38 else 0, hb=1)
        if 42 <= f < 50:
            pose.update(lean=(2, -2)[f % 2], eyes="shut", perk=0.3, hb=0)
        if f >= 50:
            pose.update(eyes="happy" if f < 56 else "open", perk=0.1)
        s = Scene(q, bg, gr, **pose)
        amount = min(10, f // 2) if f < 44 else max(0, 10 - (f - 43))
        for i in range(amount):
            a = (i * 19 + 3) % W + math.sin((f + i * 7) / 5) * 1.6
            b = (f * 0.8 + i * 11.5) % (GY + 4) - 2
            if f < 30 and b > f * 1.7:
                continue
            s.box(a, b, 1 + i % 2, 1 + i % 2, FLAKE, behind=True)
        # what stays on the head
        pile = min(5, max(0, (f - 14) // 5)) if f < 43 else max(0, 5 - (f - 42))
        if pile:
            s.box(s.cx - 2 - pile, s.head - 1, 4 + 2 * pile, 1, FLAKE)
            if pile > 2:
                s.box(s.cx - pile + 1, s.head - 2, 2 * pile - 3, 1, FLAKE)
        if pile and wear.worn("head"):  # it stays on the hat instead
            for x in range(s.cx - 2 - pile, s.cx + 2 + pile):
                top = next(y for y in range(GY) if s.im.getpixel((x, y)) in wear.INKS.values() or y >= s.head)
                s.box(x, top - (pile > 2), 1, 1 + (pile > 2), FLAKE)
        if 42 <= f < 49:
            for i in range(8):
                d = (f - 41) * 2.2 + i % 3
                sd = -1 if i % 2 else 1
                s.dot(s.cx + sd * (8 + d), s.head - 1 - i % 4 + (f - 42) ** 2 * 0.25, FLAKE)
        if 18 <= f < 38:  # one big flake finds the nose
            t = min(1, (f - 18) / 8)
            x, y = s.cx - 1 + math.sin(t * 6) * 4 * (1 - t), 4 + (s.head + 5 - 4) * t
            s.box(x, y, 2, 2, FLAKE)
            for a, b in ((0, -1), (1, 2), (-1, 1), (2, 0)):
                s.dot(x + a, y + b, SPLASH)
        if 38 <= f < 42:  # sneezed off
            for i in range(5):
                s.dot(s.cx - 5 + i * 2.4, s.head + 7 + (f - 38) * (1 + i % 2), FLAKE)
        frames.append((s.im, s.pose["dx"]))
    return frames


def cold(q, bg, gr):
    frames = []
    for f in range(56):
        worn = 13 <= f < 48
        shiver = f in range(2, 11)
        pose = {"mouth": "wavy" if shiver else "smile", "perk": -0.25 if shiver else 0.05, "lean": (1, -1)[f % 2] if shiver else 0}
        if f < 13 and f > 1:
            pose.update(left=(5, 3), right=(13, 3), hb=1)
        if 11 <= f < 17 or 48 <= f < 52:
            pose.update(eyes="shut", mouth="flat", hb=1)
        if 17 <= f < 48:
            pose.update(eyes="happy" if 17 <= f < 24 or f >= 40 else "open", hb=(f // 5) % 2)
        s = Scene(q, bg, gr, **pose)
        wrap = min(1, (f - 11) / 5) if f < 30 else min(1, max(0, (52 - f) / 5))
        if f >= 12 and wrap > 0:
            top = s.head + 11
            wide = round(18 * wrap)
            for i in range(wide):
                bend = 1 if 2 < i < 15 else 0
                s.dot(s.cx - 9 + i, top + bend - 1, SCARF_L)
                s.dot(s.cx - 9 + i, top + bend, SCARF if i % 4 else SCARF_L)
                s.dot(s.cx - 9 + i, top + bend + 1, SCARF_D)
            if wrap == 1:  # the end hangs down and swings
                swing = round(math.sin(f / 3) * 0.9)
                for j in range(5):
                    x = s.cx + 4 + (swing if j > 2 else 0)
                    s.box(x, top + 2 + j, 3, 1, (SCARF, SCARF_L)[j % 2])
                s.dot(s.cx + 4 + swing, top + 7, SCARF_D)
                s.dot(s.cx + 6 + swing, top + 7, SCARF_D)
        if 25 <= f < 40:  # breath in the cold air
            t = (f - 25) % 8
            if t < 6:
                size = 1 + t // 2
                s.box(s.cx - 5 - t, s.head + 8 - t // 2, size, size, (200, 208, 220))
        frames.append((s.im, s.pose["dx"]))
    return frames


def sun(q, bg, gr):
    frames = []
    for f in range(52):
        pose = {"mouth": "smile", "perk": 0.1}
        if 2 <= f < 11:
            pose.update(eyes="squeezed" if f > 4 else "half", perk=-0.1, mouth="flat")
        slide = min(1, max(0, (f - 8) / 5)) if f < 30 else min(1, max(0, (48 - f) / 5))
        if 13 <= f < 43:
            pose.update(hb=1 if f % 10 < 5 else 0, lean=(1, -1)[(f // 10) % 2] if 18 <= f < 38 else 0, perk=0.25)
        if f == 13:
            pose.update(jump=1)
        s = Scene(q, bg, gr, **pose)
        if 0 < slide:
            y = round(-6 + (s.head + 4 + 6) * slide)
            s.box(s.cx - 10, y - 1, 20, 1, RIM)
            for x in (s.cx - 9, s.cx + 3):
                s.box(x, y, 6, 4, GLASS)
                s.box(x - 1, y, 1, 4, RIM)
                s.box(x + 6, y, 1, 4, RIM)
                s.box(x, y + 4, 6, 1, RIM)
                s.box(x + 1, y + 1, 1, 1, GLINT)
            g = f - 20
            if 0 <= g < 6:  # a glint runs across
                for j in range(4):
                    for x in (s.cx - 9, s.cx + 3):
                        if 0 <= g - j + 1 < 6:
                            s.dot(x + g - j + 1, y + j, GLINT)
            if 26 <= f < 30:
                x, r = s.cx + 9, 2 if f in (27, 28) else 1
                for d in range(-r, r + 1):
                    s.dot(x + d, y, GLINT)
                    s.dot(x, y + d, GLINT)
        frames.append((s.im, s.pose["dx"]))
    return frames


PUFFS = ["......#####........", "....#########.###..", "..################.", "###################", "###################", ".#################.", "..###.######.####.."]


def clouded(frames, kind):
    """A small cloud drifts in from behind the edge while Peeko looks out, and leaves again."""
    out = []
    for f, frame in enumerate(frames):
        frame = frame.copy()
        w, h = frame.size

        def dot(x, y, c):
            x, y = round(x), round(y)
            if 0 <= x < w and 0 <= y < h and frame.getpixel((x, y))[3] == 0:
                frame.putpixel((x, y), (*c, 255))

        away = max(0, 1 - f / 8, (f - 27) / 8)
        left, top = 14 + round(40 * away**1.6), 5 + round(math.sin(f / 4) * 0.8)
        for i in range(8 if kind == "rain" else 7):
            speed = 3 if kind == "rain" else 2.2
            t = f - 7 - i * 1.7
            if t < 0:
                continue
            y = top + 7 + (t * speed) % 36
            begun = f - (y - top - 7) / speed
            if begun > (22 if kind == "rain" else 18):  # the last one is down before the end
                continue
            x = 16 + (i * 7) % 17
            if kind == "rain":
                for j in range(3):
                    dot(x, y + j, DROP)
            else:
                x += math.sin((f + i * 5) / 4) * 1.5
                for a in range(1 + i % 2):
                    for b in range(1 + i % 2):
                        dot(x + a, y + b, FLAKE)
        for y, row in enumerate(PUFFS):
            for x, k in enumerate(row):
                if k == "#":
                    light = y == 0 or PUFFS[y - 1][x] != "#"
                    dot(left + x, top + y, CLOUD_L if light else CLOUD_D if y > 4 else CLOUD)
        out.append(frame)
    return out


ACTS = {"rain": rain, "snow": snow, "cold": cold, "sun": sun}
