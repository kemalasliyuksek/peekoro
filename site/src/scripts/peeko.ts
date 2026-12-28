// Peeko itself: plays the sheets of the app the way crates/core/src/pet.rs does.
import type { SheetName, Theme } from "../data/cast.ts";

const WIDTH = 56;
const HEIGHT = 62;
const FRAME = 100;
const OUT_X = 2;
const POSE_TOP = 14;
const PEEK_X = 4;
const HINT = 2;
const PEEK_LOOP = 26;
/** How much faster it finishes what nobody waits for any more. */
const FADE = 200;
const WAY_OUT = ["calm-peek", "calm-walk", "calm-arrive", "calm-idle"] as const;

type Frames = Record<string, { frames: number; width: number; height: number }>;
type Mood = "calm" | "hot" | "asleep";
interface Pose {
  sheet: SheetName;
  frame: number;
  x: number;
  y: number;
  mirrored: boolean;
}

/** Thrown where a scene may end, because another one waits. */
export class Stopped extends Error {}

export class Peeko {
  readonly #paper: CanvasRenderingContext2D;
  readonly #sheets: Frames;
  /** There are many of it on the page, and they share their drawings. */
  static readonly #images = new Map<string, HTMLImageElement>();
  /** What was there before the last change, and since when it fades. */
  readonly #last = Object.assign(document.createElement("canvas"), { width: WIDTH, height: HEIGHT });
  #since = -FADE;
  #theme: Theme = "rose";
  #worn: string[] = [];
  #pose: Pose = { sheet: "calm-hint", frame: 0, x: WIDTH - 4, y: 0, mirrored: false };
  #hurried = false;
  #turn = 0;
  #running: Promise<void> = Promise.resolve();
  readonly #sleepers = new Set<() => void>();
  #urge: (() => Promise<void>) | null = null;
  #next: (() => Promise<void>) | null = null;
  #peeking = false;
  #mood: Mood = "calm";
  outside = false;
  reading = false;
  /** Nothing moves: the user or the system wants it that way. */
  still = false;

  constructor(canvas: HTMLCanvasElement, sheets: Frames, outside = false) {
    this.#paper = canvas.getContext("2d")!;
    this.#sheets = sheets;
    this.outside = outside;
    if (outside) this.#pose = { sheet: "calm-idle", frame: 0, x: OUT_X, y: POSE_TOP, mirrored: false };
  }

  /** Draws it as it is, once there is something to see it. */
  async appear() {
    await this.#load(this.#pose.sheet);
    this.#draw();
  }

  // What it looks like

  #address(folder: string, sheet: string) {
    return `/peeko/${folder}/${sheet}.png`;
  }

  #image(address: string): Promise<HTMLImageElement> {
    let image = Peeko.#images.get(address);
    if (!image) {
      image = new Image();
      image.src = address;
      Peeko.#images.set(address, image);
    }
    // A drawing that does not come must not hold up everything else
    return image.decode().then(
      () => image,
      () => image,
    );
  }

  #load(sheet: SheetName) {
    const layers = this.#worn.flatMap((thing) => [
      this.#image(this.#address(`worn/${thing}`, sheet)),
      ...(sheet === "calm-walk" ? [this.#image(this.#address(`worn/${thing}`, "calm-walk_left"))] : []),
    ]);
    return Promise.all([this.#image(this.#address(this.#theme, sheet)), ...layers]);
  }

  /** From the lowest to the highest. */
  get #layers() {
    const { sheet, mirrored } = this.#pose;
    // Walking to the left it is mirrored, but what it wears on one side stays there
    const worn = mirrored && sheet === "calm-walk" ? "calm-walk_left" : sheet;
    return [this.#address(this.#theme, sheet), ...this.#worn.map((thing) => this.#address(`worn/${thing}`, worn))];
  }

  #draw() {
    const images = this.#layers.map((address) => Peeko.#images.get(address));
    if (!images.every((image) => image?.complete)) {
      // Until all of it is there, what was drawn before stays, or it would blink
      void this.#load(this.#pose.sheet).then(() => this.#draw());
      return;
    }
    const { width, height } = this.#sheets[this.#pose.sheet]!;
    const { x, y, frame, mirrored } = this.#pose;
    const paper = this.#paper;
    paper.imageSmoothingEnabled = false;
    paper.clearRect(0, 0, WIDTH, HEIGHT);
    paper.save();
    if (mirrored) {
      paper.translate(2 * x + width, 0);
      paper.scale(-1, 1);
    }
    for (const image of images) if (image!.naturalWidth) paper.drawImage(image!, frame * width, 0, width, height, x, y, width, height);
    paper.restore();
    const left = 1 - (performance.now() - this.#since) / FADE;
    if (left <= 0) return;
    paper.save();
    paper.globalAlpha = left;
    paper.drawImage(this.#last, 0, 0);
    paper.restore();
  }

  /** What is there now fades away over what comes next. */
  #soften() {
    const last = this.#last.getContext("2d")!;
    last.clearRect(0, 0, WIDTH, HEIGHT);
    last.drawImage(this.#paper.canvas, 0, 0);
    const since = (this.#since = performance.now());
    const step = () => {
      if (this.#since !== since) return;
      this.#draw();
      if (performance.now() - since < FADE) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }

  #show(sheet: SheetName, frame: number, x = OUT_X, y = POSE_TOP, mirrored = false) {
    // Not every movement begins where another one ends
    if (sheet !== this.#pose.sheet) this.#soften();
    this.#pose = { sheet, frame, x, y, mirrored };
    this.#draw();
  }

  async wear(things: string[]) {
    await this.#ready(() => things.map((thing) => this.#address(`worn/${thing}`, this.#pose.sheet)));
    this.#soften();
    this.#worn = things;
    this.#draw();
  }

  async colour(theme: Theme) {
    if (theme === this.#theme) return;
    await this.#ready(() => [this.#address(theme, this.#pose.sheet)]);
    this.#soften();
    this.#theme = theme;
    this.#draw();
  }

  /** What it does may change while its drawings are on their way. */
  async #ready(wanted: () => string[]) {
    for (let sheet; sheet !== this.#pose.sheet; ) {
      sheet = this.#pose.sheet;
      await Promise.all(wanted().map((address) => this.#image(address)));
    }
  }

  // What it does

  /** Ends what it does and begins something else. */
  async perform(scene: () => Promise<void>) {
    const turn = ++this.#turn;
    this.#hurried = true;
    this.#urge = this.#next = null;
    this.#stir();
    await this.#running;
    if (turn !== this.#turn) return;
    this.#hurried = false;
    this.#running = scene().catch((reason: unknown) => {
      if (!(reason instanceof Stopped)) console.error(reason);
    });
  }

  /** Does this as soon as it has a moment. False if it has something in mind already, unless this
      is to come right after that. */
  urge(act: () => Promise<void>, insists = false) {
    if (this.#hurried) return false;
    if (this.#urge) {
      if (insists) this.#next = act;
      return insists;
    }
    this.#urge = act;
    this.#stir();
    return true;
  }

  #stir() {
    for (const wake of this.#sleepers) wake();
  }

  #check() {
    if (this.#hurried) throw new Stopped();
  }

  #tick(time = FRAME) {
    return new Promise<void>((done) => setTimeout(done, time));
  }

  /** A pause in which nothing changes on the screen. */
  #pause(time: number) {
    return new Promise<void>((done) => {
      const wake = () => {
        clearTimeout(timer);
        this.#sleepers.delete(wake);
        done();
      };
      const timer = setTimeout(wake, time);
      this.#sleepers.add(wake);
    });
  }

  async #play(sheet: SheetName, x = OUT_X, y = POSE_TOP, time = FRAME) {
    await this.#load(sheet);
    if (this.still) return;
    for (let frame = 0; frame < this.#sheets[sheet]!.frames && !this.#hurried; frame++) {
      this.#show(sheet, frame, x, y);
      await this.#tick(time);
    }
  }

  get #rest(): SheetName {
    return this.reading ? "calm-read_lines" : this.#mood === "asleep" ? "calm-sleep" : this.#mood === "hot" ? "hot-idle" : "calm-idle";
  }

  /** Something that plays once. */
  async act(sheet: SheetName) {
    this.#check();
    const [x, y] = this.reading ? [PEEK_X, 0] : [OUT_X, POSE_TOP];
    if (this.still) {
      // One picture out of the middle says what it does as well
      await this.#load(sheet);
      this.#show(sheet, Math.floor(this.#sheets[sheet]!.frames / 2), x, y);
      await this.#pause(6000);
    } else await this.#play(sheet, x, y);
    this.#check();
  }

  /** Something it does at the edge while it hides. */
  async corner(sheet: SheetName) {
    this.#check();
    await this.#play(sheet, PEEK_X, 0);
    this.#check();
  }

  /** Looks around the edge and goes back behind it. */
  async glance(sheet: SheetName) {
    await this.herald(sheet);
    this.#peeking = false;
    await this.#peek(PEEK_LOOP - 1, HINT, 24);
  }

  /** Looks around the edge for a while and sees what there is. */
  async watch(time: number) {
    this.#check();
    await this.#load("calm-peek");
    if (this.still) return;
    await this.#peek(HINT, PEEK_LOOP - 1, 24);
    this.#peeking = true;
    const until = performance.now() + time;
    while (performance.now() < until) await this.#peek(PEEK_LOOP, this.#sheets["calm-peek"]!.frames - 1, FRAME);
    this.#peeking = false;
    await this.#peek(PEEK_LOOP - 1, HINT, 24);
    this.#check();
  }

  /** Stands, sleeps, reads or hides for so long. */
  async stay(time: number) {
    this.#check();
    const sheet = this.#rest;
    const hidden = !this.outside && !this.reading;
    await this.#load(hidden ? "calm-hint" : sheet);
    const { frames } = this.#sheets[sheet]!;
    const until = performance.now() + time;
    if (this.still && !hidden && time < 1000) return;
    while (performance.now() < until) {
      if (this.#hurried) throw new Stopped();
      if (this.#urge) {
        const urge = this.#urge;
        await urge();
        this.#urge = this.#next;
        this.#next = null;
        this.#check();
      }
      if (this.still || hidden || this.reading) {
        // With a book it hardly moves
        if (hidden) this.#show("calm-hint", 0, WIDTH - 4, 0);
        else this.#show(sheet, 0, this.reading ? PEEK_X : OUT_X, this.reading ? 0 : POSE_TOP);
        await this.#pause(until - performance.now());
        continue;
      }
      for (let frame = 0; frame < frames && !this.#urge && !this.#hurried; frame++) {
        this.#show(sheet, frame);
        await this.#tick();
      }
    }
    this.#check();
  }

  async #peek(from: number, to: number, time: number) {
    const step = from < to ? 1 : -1;
    for (let frame = from; frame !== to + step; frame += step) {
      this.#show("calm-peek", frame, PEEK_X, 0);
      await this.#tick(time);
    }
  }

  /** Looks around the edge with news, and stays there. */
  async herald(sheet: SheetName) {
    this.#check();
    await Promise.all([...WAY_OUT, sheet].map((one) => this.#load(one)));
    if (this.still) return;
    if (!this.#peeking) await this.#peek(HINT, PEEK_LOOP - 1, 24);
    this.#peeking = true;
    await this.#play(sheet, PEEK_X, 0);
    this.#check();
  }

  async openBook() {
    this.#check();
    if (this.reading) return;
    await this.#play("calm-read_begin", PEEK_X, 0);
    this.reading = true;
  }

  async closeBook() {
    if (!this.reading) return;
    this.reading = false;
    await this.#play("calm-read_end", PEEK_X, 0);
    this.#show("calm-hint", 0, WIDTH - 4, 0);
  }

  /** One mood ends before another begins. */
  async feel(mood: Mood) {
    if (mood === this.#mood) return;
    if (this.#mood === "hot") await this.#play("hot-leave");
    if (this.#mood === "asleep") await this.#play("calm-wake");
    this.#mood = "calm";
    if (mood === "hot") await this.#play("hot-enter");
    if (mood === "asleep") await this.#play("calm-doze");
    this.#mood = mood;
  }
  get mood() {
    return this.#mood;
  }
}
