"""Peeko stretches before a break: up on its toes, to one side, to the other, and lets go."""
from pathlib import Path
from PIL import Image
from poses import BG, GR, GY, H, MORPHS, W, cell
from weather import Scene

# Where the paws are, on their way up. In 6 they reach a little
# further than in 5. The last two are for bending: only the far one stays up
PAWS = [None, ((0, 1), (19, 1)), ((-3, -1), (22, -1)), ((-6, -4), (25, -4)), ((-8, -7), (27, -7)), ((-8, -9), (27, -9)), ((-9, -10), (28, -10)), (None, (25, -11)), ((-6, -11), None)]
# lift: how far it stands on its toes. bend: to its right, seen from us to the left, in pixels
#      hb lift paws bend, and what the face does
DOWN = [(0, 0, 0, 0, "open"), (1, 0, 0, 0, "open"), (1, 0, 1, 0, "shut"), (2, 0, 1, 0, "shut"), (2, 0, 1, 0, "shut")]
UP = [(1, 0, 2, 0, "shut"), (0, 1, 3, 0, "gape"), (0, 2, 4, 0, "gape"), (0, 3, 5, 0, "gape")]
HOLD = [(0, 3, 5, 0, "gape")] * 4 + [(0, 3, 6, 0, "tense"), (0, 3, 5, 0, "tense")] * 3
SIDE = [(0, 2, 5, 1, "tense"), (0, 1, 7, 3, "tense"), (0, 0, 7, 5, "tense")] + [(0, 0, 7, 6, "tense")] * 7
BACK = [(0, 0, 7, 4, "tense"), (0, 2, 5, 2, "tense")]
OTHER = [(hb, lift, 8 if paws == 7 else paws, -bend, face) for hb, lift, paws, bend, face in SIDE + BACK]
AGAIN = [(0, 3, 6, 0, "tense"), (0, 3, 5, 0, "tense"), (0, 2, 4, 0, "ease")]
GO = [(0, 1, 4, 0, "breath"), (1, 0, 3, 0, "breath"), (2, 0, 2, 0, "breath"), (2, 0, 1, 0, "breath"), (2, 0, 0, 0, "breath"), (2, 0, 0, 0, "breath"), (1, 0, 0, 0, "breath"), (1, 0, 0, 0, "shut")]
SHAKE = [(0, 0, 0, bend, "happy") for bend in (1, -1, 1, -1, 0)]
GLAD = [(hb, 0, 0, 0, "happy") for hb in (0, 0, 1, 1, 1, 0, 0, 0)] + [(0, 0, 0, 0, "open")] * 3
STORY = DOWN + UP + HOLD + SIDE + BACK + OTHER + AGAIN + GO + SHAKE + GLAD
FACES = {
    "open": {"eyes": "open", "mouth": "smile", "perk": 0.1},
    "shut": {"eyes": "shut", "mouth": "flat", "perk": -0.25},
    "gape": {"eyes": "shut", "mouth": "open", "perk": 0.6},
    "tense": {"eyes": "squeezed", "mouth": "smile", "perk": 0.7},
    "ease": {"eyes": "shut", "mouth": "smile", "perk": 0.2},
    "breath": {"eyes": "shut", "mouth": "breath", "perk": -0.3},
    "happy": {"eyes": "happy", "mouth": "smile", "perk": 0.2},
}


def bent(im, head, body, far, bg):
    """Bends it sideways like a reed: the feet stay, the head keeps its shape, the paws go furthest."""
    out = im.copy()
    for y in range(GY - 2):
        if y >= body:
            part = 0.7 * (GY - 2 - y) / (GY - 2 - body)
        else:
            part = 0.8 if y >= head else 0.8 + 0.04 * (head - y)
        by = -round(far * part)
        out.paste(bg, (0, y, W, y + 1))
        out.paste(im.crop((0, y, W, y + 1)), (by, y))
    return out


def tilted(im, cx, body, side):
    """One pixel down on the side it bends to and up on the other. The mouth stays level."""
    out = im.copy()
    for a, b, down in ((0, cx - 4, side), (cx + 4, W, -side)):
        out.paste(im.crop((a, 1, b, body - 1)), (a, 1 + down))
    return out


def apart(s, shoulder, paw, q, bg):
    """Leaves a gap between a raised arm and the gills behind it, or they become one."""
    x, y = s.cx - 11, s.body + s.pose["hb"]
    far = max(abs(paw[0] - shoulder[0]), abs(paw[1] - shoulder[1]))
    for i in range(far + 1):
        a, b = (round(m + (n - m) * i / far) for m, n in zip(shoulder, paw))
        for u in range(-1, 3):
            for v in range(-1, 5 if i <= far // 2 else 4):
                spot = x + a + u, y + b + v
                face = 0 <= spot[0] - x < 22 and s.head <= spot[1] < s.head + 12
                if not face and 0 <= spot[0] < W and s.im.getpixel(spot) in (q["g"], q["g2"]):
                    s.im.putpixel(spot, bg)


def tidy(s, q, bg):
    """Drops what is left of a gill on the far side of an arm."""
    im, todo, held = s.im, [(s.cx, s.head + 5)], set()
    while todo:
        x, y = todo.pop()
        if (x, y) in held or not (0 <= x < W and 0 <= y < GY) or im.getpixel((x, y)) == bg:
            continue
        held.add((x, y))
        todo += [(x + a, y + b) for a in (-1, 0, 1) for b in (-1, 0, 1)]
    for y in range(GY):
        for x in range(W):
            if (x, y) not in held and im.getpixel((x, y)) in (q["g"], q["g2"]):
                im.putpixel((x, y), bg)


def stretch(q, bg, gr):
    frames = []
    for hb, lift, paws, bend, face in STORY:
        pose = {"hb": hb, "jump": lift, **FACES[face]}
        if paws:
            pose["left"], pose["right"] = PAWS[paws]
        if abs(bend) == 1 and not lift:  # shakes its head
            pose["lean"], bend = bend, 0
        s = Scene(q, bg, gr, **pose)
        for x in (4, 15) if lift else ():  # on its toes
            s.box(s.cx - 11 + x, GY - 2 - lift, 3, lift, q["c"])
            s.box(s.cx - 11 + x, GY - 2, 3, 2, bg)
            s.box(s.cx - 11 + x + (x < 9), GY - 2, 2, 2, q["d"])
        if paws > 1:
            for side, paw in enumerate(PAWS[paws]):
                if not paw:
                    continue
                apart(s, (4 + 12 * side, 1), paw, q, bg)
            tidy(s, q, bg)
        if bend:
            s.im = bent(s.im, s.head, s.body, bend, bg)
            if abs(bend) > 3:
                s.im = tilted(s.im, s.cx - round(0.8 * bend), s.body, 1 if bend > 0 else -1)
            tidy(s, q, bg)
        frames.append((s.im, 0))
    return frames


ACTS = {"stretch": stretch}


def preview(q, bg, gr):
    idle = [cell(q, 0, f, bg, gr) for f in range(24)]
    return idle[:10] + [im for im, _ in stretch(q, bg, gr)] + idle[:12]


if __name__ == "__main__":
    size = 7
    rows = [preview(MORPHS[0], BG, GR), preview(MORPHS[0], (246, 246, 248), (222, 222, 228))]
    frames = []
    for pair in zip(*rows):
        sheet = Image.new("RGB", (2 * W * size + 8, H * size), (20, 20, 22))
        for i, im in enumerate(pair):
            sheet.paste(im.resize((W * size, H * size), 0), (i * (W * size + 8), 0))
        frames.append(sheet)
    out = Path(__file__).parent / "gifs" / "stretch.gif"
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=100, loop=0)
