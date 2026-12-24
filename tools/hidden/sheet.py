"""Puts screenshots of the part around Peeko side by side: sheet.py <result.png> <screenshot>..."""
import sys
from PIL import Image

PART = (770, 100, 1280, 330)
COLUMNS = 4

result, *shots = sys.argv[1:]
w, h = PART[2] - PART[0], PART[3] - PART[1]
sheet = Image.new("RGB", (COLUMNS * w, -(-len(shots) // COLUMNS) * h))
for i, shot in enumerate(shots):
    sheet.paste(Image.open(shot).convert("RGB").crop(PART), (i % COLUMNS * w, i // COLUMNS * h))
sheet.save(result)
