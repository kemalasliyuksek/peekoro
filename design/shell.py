"""A shell the sea brings Peeko once a day: a small wave leaves it, Peeko listens to it and puts it away."""
import math
import sys
from pathlib import Path
from PIL import Image
import pastimes
from hobbies import ASIDE
from money import water
from stage import GY, SPARK, Story, between, ease
from wear import SHELL, SHELL_D, SHELL_L

LIES = 43  # where the wave leaves it
INK = {"o": SHELL_D, "L": SHELL_L, "H": SHELL}
# A spiral, so that nobody takes it for the shell of the necklace. It opens at the lower right
ROWS = [
    "..ooooo...", ".oLLLLLo..", "oLLoooLLo.", "oLoLLHoLo.", "oLoHooHLo.",
    "oLoLHHHLo.", "oLLoooooo.", ".oHLLLLLLo", "..oHHHHHHo", "...oooooo.",
]  # fmt: skip
SOUND = (118, 178, 236)


def shell(s, x, y, behind=False):
    """x, y: the middle"""
    s.sprite(ROWS, x, y, INK, behind=behind)


def picture():
    """What the window counts with"""
    image = Image.new("RGBA", (len(ROWS[0]), len(ROWS)))
    for y, row in enumerate(ROWS):
        for x, ink in enumerate(row):
            if ink in INK:
                image.putpixel((x, y), (*INK[ink], 255))
    return image


def held(s, paw, behind=False):
    """In its right paw, which is given in the numbers of the pose"""
    shell(s, s.left + paw[0] + 6, s.body + paw[1] - 4, behind)
    s.show_paw(*paw)


def shines(s, x, y, i):
    """Sparks fly from it, only away from the face"""
    age = i % 6
    for n in range(4):
        a = math.radians(-85 + 28 * n)
        s.dot(x + (6 + age) * math.cos(a), y + (6 + age) * math.sin(a), (SPARK, SHELL_L)[n % 2])


def lying(s):
    shell(s, LIES, GY - 5)
    s.shadow(LIES, 8)


def found(q, bg, gr):
    story = Story()
    aside = {"dx": ASIDE}
    story.add(2)

    def comes(s, i, t):
        """The wave runs in, stops and runs out again"""
        front = between(60, 34, ease(i / 9)) if i < 12 else between(34, 62, ease((i - 11) / 10))
        water(s, i, between(5, 8, ease(i / 9)), front)
        if i < 10:
            shell(s, max(LIES, front + 9), GY - 5 - round(1 * (1 - ease((i - 5) / 4))))
        else:
            lying(s)

    story.add(22, comes, dx=lambda i, t: round(ASIDE * ease(i / 7)), look=lambda i, t: (1, 0) if i < 7 else (1, 1),
              mouth=lambda i, t: "breath" if 8 <= i < 17 else "smile", perk=lambda i, t: 0.4 if 8 <= i < 14 else 0.12, hb=lambda i, t: i // 5 % 2)
    # looks closer, goes there and picks it up
    story.add(5, lambda s, i, t: lying(s), look=(1, 1), lean=-1, mouth="flat", hb=[0, 0, 1, 1, 0], **aside)
    story.add(6, lambda s, i, t: lying(s), look=(1, 1), dx=[-7, -5, -4, -3, -1, 0], jump=[1, 2, 0, 1, 2, 0], perk=0.25)
    story.add(3, lambda s, i, t: lying(s), look=(1, 1), hb=[1, 2, 2], lean=-1, right=[(19, 3), (22, 4), (24, 4)])
    lift = [(23, 3), (22, 1), (21, -1), (21, -2)]
    story.add(4, lambda s, i, t: held(s, lift[i]), right=lift, look=[(1, 1), (1, 1), (1, 0), (1, 0)], hb=[2, 1, 0, 0], perk=0.2)
    story.add(5, lambda s, i, t: held(s, (21, -2)), right=(21, -2), look=(1, 0), mouth="breath", perk=0.35)
    # holds it to its head: the sea is in there
    ear = (21, -7)

    def hears(s, i, t):
        held(s, ear)
        x, y = s.left + ear[0] + 7, s.body + ear[1] - 11
        for n in range(3):  # small waves rise from it
            age = i - n * 4
            if age >= 0 and (age := age % 12) < 9:
                for a, b in enumerate((1, 0, 0, 1, 1, 0)[: 6 - age // 4]):
                    s.dot(x + a - 1 + (1, 2, 1, 0)[age // 2 % 4], y - age + b, SOUND)

    story.add(2, lambda s, i, t: held(s, ((21, -4), (21, -6))[i]), right=[(21, -4), (21, -6)], look=(1, 0), lean=[0, -1])
    story.add(18, hears, right=ear, eyes=["open"] * 3 + ["shut"] * 15, look=(1, -1), mouth="smile", lean=lambda i, t: (-1, -1, -1, -2, -2, -2)[i % 6], hb=lambda i, t: i // 6 % 2, perk=0.15)
    # it is a good one
    story.add(2, lambda s, i, t: held(s, ((21, -5), (21, -3))[i]), right=[(21, -5), (21, -3)], eyes="wide", mouth="breath", perk=0.4)
    story.add(12, lambda s, i, t: (shines(s, s.left + 27, s.body - 8, i), held(s, (21, -4))), right=(21, -4), eyes="happy", mouth="open", perk=0.4,
              jump=lambda i, t: (0, 1, 2, 1)[i % 4] if i < 8 else 0, hb=lambda i, t: i % 2 if i >= 8 else 0)
    # and goes behind its back
    away = [(21, -1), (20, 1), (18, 3), (15, 4), (14, 3), (16, 4)]
    behind = {2: 21, 3: 18}

    def hides(s, i, t):
        if i < 2:
            held(s, away[i])
        elif i in behind:
            shell(s, s.left + behind[i], s.body + 1, True)

    story.add(6, hides, right=away, look=[(1, 0), (1, 1), (1, 1), (1, 1), (0, 0), (0, 0)], lean=[0, 0, 1, 1, 1, 0])
    story.add(4, eyes=["happy"] * 3 + ["open"], hb=[1, 0, 1, 0])
    return story.play(q, bg, gr)


ACTS = {"shell": found}

if __name__ == "__main__":
    frames = pastimes.on_both_grounds(found, *map(int, sys.argv[1:2]))
    frames[0].save(Path(__file__).parent / "gifs" / "shell.gif", save_all=True, append_images=frames[1:], duration=100, loop=0)
    print(len(frames))
