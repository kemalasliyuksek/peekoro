# Peeko character design

Peeko is an axolotl, the default pet of Peekoro. This folder holds the pixel-art prototypes.

- `poses.py`: 16 poses, 8 colour morphs, and the side-view desk scene kept for later use
- `edge_peek.py`: the opening move, when the mouse reaches the screen edge
- `render.sh`: renders everything into `gifs/`

## Design rules

- Three gills per side in every pose, unless hidden behind the screen edge. They show the mood: up when happy, hanging when sad or asleep.
- Arms are short, in one piece, start at the shoulder and have no elbow. They move with the body.
- Paws are blunt and rounded. Use fingers only when a raised hand is the point (waving, celebrating, needing approval), and never move a single finger alone.
- Thinking uses no hand.
- Poses must not look human: no waist, no long torso, no spread arms at the edge.
- At the screen edge, draw only what fits inside the screen. The body always runs past the edge, and only the tail shows above the head.
- Keep the mouth level on a tilted head: at 5 px wide, a tilt breaks its shape.
- While hidden, only two paw tips stay on the edge. They rest almost all the time and tap once every few minutes. The peek starts from these same pixels.
- Morphs change the palette only.

## Known weak spots

- Sleeping and error look alike from a distance.
- Paws stand out less on dark morphs.
- Tilted sprites have slightly jagged edges and need hand cleanup for the final version.
