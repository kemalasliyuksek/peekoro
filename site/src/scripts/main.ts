import type { SheetName, Theme } from "../data/cast.ts";
import type { Choice, Step } from "../data/copy.ts";
import { Peeko } from "./peeko.ts";

const root = document.documentElement;
const all = <T extends HTMLElement>(what: string, within: ParentNode = document) => [...within.querySelectorAll<T>(what)];
const one = <T extends HTMLElement>(what: string, within: ParentNode = document) => within.querySelector<T>(what);
const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const data = JSON.parse(byId("data").textContent!) as {
  language: string;
  lines: Record<string, string[]>;
  choices: Record<string, readonly Choice[]>;
  asks: { text: string; answer: string; act: SheetName }[];
  tracks: [string, string][];
  reactions: Record<string, string[]>;
  edgeLines: string[];
  sheets: ConstructorParameters<typeof Peeko>[1];
};
const wait = (time: number) => new Promise((done) => setTimeout(done, time));

const said = new Map<string, number>();
/** Its lines take turns, so that it does not repeat itself. */
function line(about: string) {
  const lines = data.lines[about]!;
  const turn = said.get(about) ?? 0;
  said.set(about, turn + 1);
  return lines[turn % lines.length]!;
}

/** What Peeko says. The bubble grows with it. */
class Bubble {
  #turn = 0;
  readonly #text: HTMLElement;
  constructor(readonly box: HTMLElement) {
    this.#text = one(".text", box)!;
  }
  async say(words: string, aloud = false) {
    const turn = ++this.#turn;
    if (aloud) byId("spoken").textContent = words;
    if (!words) {
      this.box.toggleAttribute("data-off", true);
      return;
    }
    if (!this.box.hasAttribute("data-off")) {
      if (this.#text.textContent === words) return;
      this.#text.style.opacity = "0";
      await wait(100);
      if (turn !== this.#turn) return;
    }
    this.#text.textContent = words;
    // It opens at its size. Only from one sentence to the next it grows
    this.box.classList.toggle("opens", this.box.hasAttribute("data-off"));
    this.measure();
    void this.box.offsetWidth;
    this.box.classList.remove("opens");
    this.box.toggleAttribute("data-off", false);
    this.#text.style.opacity = "1";
  }
  measure() {
    const cell = parseFloat(getComputedStyle(this.box).getPropertyValue("--p")) || 4;
    // A sentence in two lines leaves some of its width free
    const words = document.createRange();
    words.selectNodeContents(this.#text);
    this.box.style.width = `${Math.ceil(words.getBoundingClientRect().width) + 10 * cell}px`;
    this.box.style.height = `${Math.ceil(this.#text.offsetHeight) + 6 * cell}px`;
  }
}

const REACTIONS = ["giggle", "jump", "love", "surprise", "wave"] as const;

/** One of the many Peekos of the page. It only does something while it can be seen. */
class Actor {
  readonly peeko: Peeko;
  readonly bubble: Bubble | null;
  steps: readonly Step[];
  /** Called after each round, and may give it something else to do. */
  onRound: () => void = () => {};
  #seen = false;
  #clicks: number[] = [];
  #reaction = Math.floor(Math.random() * REACTIONS.length);

  constructor(readonly box: HTMLElement) {
    this.peeko = new Peeko(one<HTMLCanvasElement>("canvas", box)!, data.sheets, true);
    const bubble = one(".speech", box);
    this.bubble = bubble && new Bubble(bubble);
    this.steps = JSON.parse(box.dataset.loop!) as Step[];
    one(".touch", box)?.addEventListener("click", () => this.#touched());
  }

  see(seen: boolean) {
    if (seen === this.#seen) return;
    this.#seen = seen;
    if (seen) this.begin();
    else void this.peeko.perform(async () => {});
  }

  begin(before?: () => Promise<void>) {
    if (!this.#seen) return;
    void this.peeko.perform(async () => {
      await this.peeko.appear();
      await before?.();
      for (;;) {
        const steps = this.steps;
        // A little of its own time, or all of them would move as one
        if (!steps.length) await this.peeko.stay(4000 + Math.random() * 3000);
        for (const step of steps) await this.#do(step);
        this.onRound();
      }
    });
  }

  async #do([what, about, rest]: Step) {
    this.onStep(what);
    if (what === "hot" || what === "calm" || what === "asleep") {
      if (about) void this.bubble?.say(line(about));
      await this.peeko.feel(what);
    } else {
      if (about) void this.bubble?.say(line(about));
      if (what.startsWith("calm-") && this.peeko.mood === "hot") await this.peeko.feel("calm");
      if (what !== "calm-idle") await this.peeko.act(what);
    }
    await this.peeko.stay(rest);
  }

  /** Once, before it goes on with what it does. */
  answer(words: string, act: SheetName) {
    this.begin(async () => {
      void this.bubble?.say(line("thinking"));
      await this.peeko.act("calm-ponder");
      await this.peeko.act("calm-found");
      void this.bubble?.say(words, true);
      this.onAnswer(words);
      await this.peeko.act("calm-talk_paw");
      await this.peeko.act(act);
      await this.peeko.stay(3500);
    });
  }
  onAnswer: (words: string) => void = () => {};
  onStep: (what: Step[0]) => void = () => {};

  #touched() {
    const now = performance.now();
    this.#clicks = [...this.#clicks.filter((time) => now - time < 3000), now];
    const dizzy = this.#clicks.length >= 6;
    if (dizzy) this.#clicks = [];
    const act = dizzy ? "dizzy" : REACTIONS[this.#reaction % REACTIONS.length]!;
    const took = this.peeko.urge(async () => {
      const mood = this.peeko.mood;
      if (mood !== "calm") await this.peeko.feel("calm");
      void this.bubble?.say(line(act), true);
      await this.peeko.act(`calm-${act}`);
      if (mood !== "calm") await this.peeko.feel(mood);
    }, dizzy);
    if (took) this.#reaction++;
  }
}

const actors = new Map(all("[data-actor]").map((box) => [box, new Actor(box)]));
const actorIn = (within: ParentNode) => actors.get(one(".perch [data-actor]", within)!)!;

// Only what can be seen moves

const seen = new IntersectionObserver(
  (entries) => {
    for (const { isIntersecting, target } of entries) actors.get(target as HTMLElement)?.see(isIntersecting);
  },
  { rootMargin: "300px" },
);
for (const box of actors.keys()) seen.observe(box);

const links = all<HTMLAnchorElement>("[data-lead]");
// Starts before it can be seen, so that nobody sees it start
const nearby = new IntersectionObserver(
  (entries) => {
    for (const { isIntersecting, target } of entries) target.classList.toggle("seen", isIntersecting);
  },
  { rootMargin: "250px" },
);
let current = "hello";
const middle = new IntersectionObserver(
  (entries) => {
    for (const { isIntersecting, target } of entries) {
      if (!isIntersecting) continue;
      current = target.id;
      for (const link of links) {
        if (link.dataset.lead === current) link.setAttribute("aria-current", "true");
        else link.removeAttribute("aria-current");
      }
      document.body.classList.toggle("scrolled", current !== "hello");
    }
  },
  { rootMargin: "-45% 0px -54% 0px" },
);
for (const section of all("main > section")) {
  nearby.observe(section);
  middle.observe(section);
}

// The rooms: what one chooses is what Peeko does there. Until then it goes through all of it

/** On a phone what one chose may happen below the screen. */
function reveal(section: HTMLElement) {
  const { bottom } = one(".perch", section)!.getBoundingClientRect();
  if (bottom > innerHeight) one(".perch", section)!.scrollIntoView({ block: "end" });
}

const states = new Map<string, (state: string) => void>();
for (const [room, choices] of Object.entries(data.choices)) {
  const section = byId(room);
  const actor = actorIn(section);
  const keys = all<HTMLButtonElement>("[data-choice]", section);
  let at = 0;
  let chosen = false;
  const show = (index: number) => {
    at = index;
    const { state, steps } = choices[index]!;
    section.dataset.state = state;
    keys.forEach((key, i) => key.setAttribute("aria-pressed", String(i === index)));
    actor.steps = steps;
    states.get(room)?.(state);
  };
  actor.onRound = () => {
    if (!chosen && !actor.peeko.still) show((at + 1) % choices.length);
  };
  keys.forEach((key, index) =>
    key.addEventListener("click", () => {
      chosen = true;
      show(index);
      void actor.bubble?.say("");
      actor.begin();
      reveal(section);
    }),
  );
}

// The panel of the computer

const computer = byId("computer");
function reading(id: string, value: number, note?: string, alarming = false) {
  const row = one(`[data-reading=${id}]`, computer)!;
  one(".value", row)!.textContent = row.dataset.percent!.replace("{ $n }", String(Math.round(value)));
  all(".blocks i", row).forEach((block, i) => block.classList.toggle("on", i < Math.max(1, Math.round((value * 17) / 100))));
  if (note) one(".extra", row)!.textContent = note;
  row.classList.toggle("alarming", alarming);
}
let heat = 0;
let wanted = 0;
const flow = { down: Array<number>(17).fill(0), up: Array<number>(17).fill(0) };
const number = new Intl.NumberFormat(data.language, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
function measure() {
  if (!computer.classList.contains("seen") || (root.classList.contains("still") && heat === wanted)) return;
  heat = root.classList.contains("still") ? wanted : heat + (wanted - heat) * 0.45;
  if (Math.abs(heat - wanted) < 0.02) heat = wanted;
  const temperature = Math.round(48 + heat * 46 + Math.random() * 1.5);
  reading("cpu", 6 + heat * 91 + Math.random() * 2, `${temperature}°C`, temperature >= 90);
  reading("gpu", 2 + Math.random() * 3);
  reading("ram", 39 + heat * 16);
  for (const fan of all("[data-fan]", computer)) fan.textContent = String(Math.round((Number(fan.dataset.fan) + heat * 2600) / 10) * 10);
  for (const way of ["down", "up"] as const) {
    const rate = Math.random() ** 3 * (way === "down" ? 6 : 1.2);
    flow[way] = [...flow[way].slice(1), rate];
    const blocks = one(`[data-net=${way}]`, computer)!;
    all("s", blocks).forEach((bar, i) => bar.style.setProperty("--level", String(Math.min(3, Math.ceil(flow[way][i]! * (way === "down" ? 0.7 : 3))))));
    one(".value", blocks.parentElement!)!.textContent = number.format(rate);
  }
}
states.set("computer", (state) => {
  wanted = state === "hot" ? 1 : 0;
});
measure();
setInterval(measure, 1000);

states.set("agents", (state) => {
  const agent = one("[data-agent]", byId("agents"))!;
  agent.textContent = state === "waits" ? agent.dataset.waits! : state === "done" ? agent.dataset.done! : agent.dataset.works!;
  agent.classList.toggle("waits", state === "waits");
  if (state !== "limits") limit(62);
});
/** How much is used. The bowl is empty when all of it is, and full again after the reset. */
function limit(used: number) {
  const row = one("[data-reading=session]", byId("agents"))!;
  one(".value", row)!.textContent = row.dataset.percent!.replace("{ $n }", String(used));
  all(".blocks i", row).forEach((block, i) => block.classList.toggle("on", i < Math.max(1, Math.round((used * 17) / 100))));
}
actorIn(byId("agents")).onStep = (what) => {
  if (what === "calm-hungry") limit(96);
  if (what === "calm-fed") limit(4);
};

// Clocks, in the numbers of the app

function write(where: HTMLElement, time: string) {
  if (where.dataset.shows === time) return;
  where.dataset.shows = time;
  const signs = byId<HTMLTemplateElement>("digits").content;
  where.replaceChildren(...[...time].map((sign) => one(sign === ":" ? ".dx" : `.d${sign}`, signs)!.cloneNode(true)));
}
const two = (n: number) => String(n).padStart(2, "0");
let left = 25 * 60 - 4;
let rest = 5 * 60 - 9;
function clocks() {
  const now = new Date();
  for (const clock of all("[data-now]")) write(clock, `${two(now.getHours())}:${two(now.getMinutes())}`);
  for (const date of all("[data-date]")) date.textContent = now.toLocaleDateString(data.language, { weekday: "long", day: "numeric", month: "long" });
  for (const day of all("[data-day]"))
    day.textContent = new Date(now.getFullYear(), now.getMonth(), now.getDate() + Number(day.dataset.day)).toLocaleDateString(data.language, { weekday: "short" });
  if (!root.classList.contains("still")) {
    left = left > 1 ? left - 1 : 25 * 60;
    rest = rest > 1 ? rest - 1 : 5 * 60;
  }
  for (const clock of all("[data-left]")) write(clock, `${two(Math.floor(left / 60))}:${two(left % 60)}`);
  for (const clock of all("[data-rest]")) write(clock, `${two(Math.floor(rest / 60))}:${two(rest % 60)}`);
  for (const clock of all("[data-alarm]")) write(clock, "07:30");
}
clocks();
setInterval(clocks, 1000);

// The music

const music = byId("music");
const player = byId("player");
const dancer = actorIn(music);
const DANCE: readonly Step[] = [["calm-music", "music", 300], ["calm-music", null, 300]]; // prettier-ignore
let track = 0;
let playing = true;
let at = 41;
function play(on: boolean) {
  playing = on;
  player.classList.toggle("playing", on);
  const button = byId<HTMLButtonElement>("play");
  button.setAttribute("aria-label", on ? button.dataset.pause! : button.dataset.play!);
  dancer.steps = on ? DANCE : [["calm-idle", "quiet", 5000], ["calm-look", null, 4000]]; // prettier-ignore
  dancer.begin();
}
async function skip(by: number) {
  track = (track + by + data.tracks.length) % data.tracks.length;
  at = 0;
  player.classList.add("changing");
  await wait(140);
  const [title, artist] = data.tracks[track]!;
  one("[data-title]", player)!.textContent = title;
  one("[data-artist]", player)!.textContent = artist;
  player.dataset.track = String(track);
  player.classList.remove("changing");
  tell();
  if (!playing) play(true);
}
function tell() {
  player.style.setProperty("--at", String(at / 184));
  one("[data-at]", player)!.textContent = `${Math.floor(at / 60)}:${two(at % 60)}`;
}
byId("play").addEventListener("click", () => play(!playing));
byId("next").addEventListener("click", () => void skip(1));
byId("back").addEventListener("click", () => void skip(-1));
dancer.steps = DANCE;
tell();
setInterval(() => {
  if (!playing || !music.classList.contains("seen") || root.classList.contains("still")) return;
  at++;
  if (at > 184) void skip(1);
  else tell();
}, 1000);

// The chat

const chat = byId("chat");
const talker = actorIn(chat);
const log = one("[data-log]", chat)!;
function note(words: string, mine: boolean) {
  const entry = document.createElement("p");
  entry.textContent = words;
  if (mine) entry.className = "mine";
  log.append(entry);
  while (log.childElementCount > 8) log.firstElementChild!.remove();
}
talker.onAnswer = (words) => note(words, false);
note(data.lines.chat![0]!, false);
for (const button of all<HTMLButtonElement>("[data-ask]"))
  button.addEventListener("click", () => {
    const { text, answer, act } = data.asks[Number(button.dataset.ask)]!;
    note(text, true);
    reveal(chat);
    talker.answer(answer, act);
  });

// The plant

const garden = byId("garden");
const gardener = actorIn(garden);
const stages = all<HTMLButtonElement>("[data-stage]");
let stage = 0;
let picked = false;
function grow(index: number) {
  stage = index;
  stages.forEach((key, i) => {
    key.setAttribute("aria-pressed", String(i === index));
    key.classList.toggle("grown", i < index);
  });
  gardener.steps = [
    [stages[index]!.dataset.stage as SheetName, null, 1200],
    ...(index === stages.length - 1 ? [["calm-shell", "shell", 1800] as const] : []),
  ];
}
gardener.onRound = () => {
  if (!picked && !gardener.peeko.still) grow((stage + 1) % stages.length);
};
stages.forEach((key, index) =>
  key.addEventListener("click", () => {
    picked = true;
    grow(index);
    gardener.begin();
  }),
);
grow(0);

// The wardrobe. What it wears there, it wears everywhere

function paint(theme: Theme) {
  root.dataset.theme = theme;
  for (const button of all("[data-colour]")) button.setAttribute("aria-pressed", String(button.dataset.colour === theme));
  for (const { peeko } of [...actors.values(), edge]) void peeko.colour(theme);
}
let worn: Record<string, string> = {};
function dress() {
  for (const button of all("[data-thing]")) button.setAttribute("aria-pressed", String(worn[button.dataset.place!] === button.dataset.thing));
  for (const { peeko } of [...actors.values(), edge]) void peeko.wear(Object.values(worn));
}
for (const button of all("[data-colour]"))
  button.addEventListener("click", () => {
    paint(button.dataset.colour as Theme);
    model.react("love");
  });
for (const button of all("[data-thing]"))
  button.addEventListener("click", () => {
    const { place, thing } = button.dataset as { place: string; thing: string };
    if (worn[place] === thing) delete worn[place];
    else worn[place] = thing;
    dress();
  });
const model = {
  actor: actorIn(byId("wardrobe")),
  react(act: "love") {
    this.actor.peeko.urge(async () => {
      void this.actor.bubble?.say(line(act));
      await this.actor.peeko.act(`calm-${act}`);
    });
  },
};

// The one that really lives at the edge

const CORNERS = ["bubble", "yoyo", "peep", "butterfly", "tail", "drum"] as const;
const narrow = matchMedia("(max-width: 899px)");
const edgeBox = byId("edge");
const edge = {
  peeko: new Peeko(one<HTMLCanvasElement>("canvas", edgeBox)!, data.sheets),
  bubble: new Bubble(one(".speech", edgeBox)!),
  turn: 0,
  busy: false,
  live() {
    void this.peeko.perform(async () => {
      await this.peeko.appear();
      for (let i = 0; ; i++) {
        // While one focuses it reads there, as in the app
        if (current === "focus") await this.peeko.openBook();
        else await this.peeko.closeBook();
        await this.peeko.stay(this.peeko.reading ? 6000 : 700);
        if (this.peeko.reading) continue;
        // On a phone it would stand in front of the words
        if (i % 2 === 0 && !narrow.matches) await this.peeko.watch(6000);
        if (!document.hidden) await this.peeko.corner(`calm-corner_${CORNERS[Math.floor(i / 2) % CORNERS.length]!}`);
      }
    });
  },
  call() {
    if (this.busy) return;
    this.busy = true;
    const took = this.peeko.urge(async () => {
      try {
        await this.peeko.closeBook();
        void this.bubble.say(data.edgeLines[this.turn++ % data.edgeLines.length]!);
        if (this.peeko.still) await wait(3000);
        else await this.peeko.glance("calm-peek_talk");
      } finally {
        void this.bubble.say("");
        // Or it would come out again at once for a pointer that only rests there
        setTimeout(() => (this.busy = false), 1500);
      }
    });
    if (!took) this.busy = false;
  },
};
one("button", edgeBox)!.addEventListener("click", () => edge.call());
one("button", edgeBox)!.addEventListener("pointerenter", (event) => {
  if (event.pointerType === "mouse") edge.call();
});

const menu = one<HTMLDetailsElement>(".menu")!;
menu.addEventListener("click", (event) => {
  if ((event.target as HTMLElement).closest("a")) menu.open = false;
});
document.addEventListener("click", (event) => {
  if (!menu.contains(event.target as Node)) menu.open = false;
});
document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape" || !menu.open) return;
  menu.open = false;
  one("summary", menu)!.focus();
});

// Dark or light, and whether anything moves

const mode = byId<HTMLButtonElement>("mode");
const night = matchMedia("(prefers-color-scheme: dark)");
const isDark = () => (root.dataset.mode ? root.dataset.mode === "dark" : night.matches);
const nameMode = () => (mode.textContent = isDark() ? mode.dataset.light! : mode.dataset.dark!);
mode.addEventListener("click", () => {
  root.dataset.mode = isDark() ? "light" : "dark";
  nameMode();
});
night.addEventListener("change", nameMode);
nameMode();

const still = byId<HTMLButtonElement>("still");
const calm = matchMedia("(prefers-reduced-motion: reduce)");
function hold(on: boolean) {
  root.classList.toggle("still", on);
  still.textContent = on ? still.dataset.lively! : still.dataset.still!;
  for (const actor of actors.values()) {
    actor.peeko.still = on;
    actor.begin();
  }
  edge.peeko.still = on;
  edge.live();
}
still.addEventListener("click", () => hold(!edge.peeko.still));
calm.addEventListener("change", () => hold(calm.matches));

// The other language goes on where this one was. Nothing of it stays in the browser after that

const KEPT = "peekoro-language-switch";
const language = byId<HTMLAnchorElement>("language");
language.addEventListener("click", () => {
  language.hash = current === "hello" ? "" : current;
  sessionStorage.setItem(KEPT, JSON.stringify({ theme: root.dataset.theme, mode: root.dataset.mode, worn, still: edge.peeko.still }));
});
const kept = sessionStorage.getItem(KEPT);
sessionStorage.removeItem(KEPT);
const before = kept ? (JSON.parse(kept) as { theme?: Theme; mode?: string; worn: Record<string, string>; still: boolean }) : null;
if (before?.theme) paint(before.theme);
if (before?.mode) {
  root.dataset.mode = before.mode;
  nameMode();
}
if (before) {
  worn = before.worn;
  dress();
}
hold(before?.still ?? calm.matches);

// A sentence changes its width with the window
addEventListener("resize", () => {
  for (const { bubble } of actors.values()) bubble?.measure();
});
