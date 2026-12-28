// What the site needs of Peeko's drawings. A name that the app does not have stops the build.
export const THEMES = ["rose", "lavender", "gold", "mint", "ocean", "coal"] as const;
export type Theme = (typeof THEMES)[number];

export const WEAR = {
  head: ["beanie", "straw_hat", "crown", "flower", "sailor_cap", "pirate_hat"],
  face: ["glasses", "monocle", "goggles"],
  neck: ["scarf", "bow_tie", "starfish", "necklace", "garland"],
} as const;
export type Place = keyof typeof WEAR;

export const SHEETS = [
  // At the edge
  "calm-hint", "calm-peek", "calm-peek_talk", "calm-corner_bubble", "calm-corner_butterfly", "calm-corner_drum",
  "calm-corner_peep", "calm-corner_tail", "calm-corner_yoyo", "calm-read_begin", "calm-read_lines", "calm-read_end",
  "calm-walk", "calm-turn", "calm-arrive", "calm-idle",
  // When it is clicked
  "calm-giggle", "calm-love", "calm-jump", "calm-wave", "calm-surprise", "calm-dizzy", "calm-look",
  // What it tells
  "hot-enter", "hot-idle", "hot-leave", "hot-puff",
  "calm-work", "calm-ask", "calm-done", "calm-hungry", "calm-fed",
  "calm-rain", "calm-snow", "calm-cold", "calm-sun",
  "calm-toss", "calm-rise", "calm-sink",
  "calm-music", "calm-stretch", "calm-book",
  "calm-ponder", "calm-think", "calm-found", "calm-talk", "calm-talk_paw",
  "calm-doze", "calm-sleep", "calm-dream", "calm-wake", "calm-yawn",
  // Its own pastimes
  "calm-somersault", "calm-ukulele", "calm-telescope", "calm-magic", "calm-painting", "calm-kite", "calm-rope", "calm-game",
  "calm-ball", "calm-cocoa", "calm-butterfly", "calm-bubbles", "calm-plane", "calm-snow_peeko", "calm-tag", "calm-blocks_stand",
  "calm-blocks_fall", "calm-chase", "calm-sit", "calm-held", "calm-shell",
  "calm-sprout", "calm-leaves", "calm-tall", "calm-bud", "calm-bloom",
] as const; // prettier-ignore
export type SheetName = (typeof SHEETS)[number];
