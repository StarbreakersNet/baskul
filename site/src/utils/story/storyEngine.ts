import { pathsOf } from "@/utils/line/drawing";
import { ElasticLine } from "@/utils/line/elasticLine";
import type { LinePoint } from "@/utils/line/path";
import { clamp, ease, mix } from "@/utils/math";
import { Spring } from "@/utils/spring";
import {
  CHAPTER,
  CHAPTERS,
  LAST_CHAPTER,
  roomsOf,
  shapesOf,
  tangleAt,
  type Room,
} from "@/utils/story/chapters";
import { cursorAt } from "@/utils/story/cursor";
import { cablesOf, devicesOf } from "@/utils/story/devices";
import { placeOf, transformOf, type StageLayout } from "@/utils/story/layout";
import { mixPoses, POSE_LENGTH, poseOf } from "@/utils/story/pose";

type Position = [x: number, y: number];

/** Le curseur suit la souris, puis reprend son chemin après ce délai, en secondes. */
const FOLLOW_SECONDS = 2.2;
const FOLLOWING_CHAPTERS: number[] = [CHAPTER.tangle, CHAPTER.here, CHAPTER.there, CHAPTER.evening];

const POINTER_SCALE = 2.5;
const FLOOD_RADIUS = 400;
const KEYS_PER_SECOND = 5;
const KEY_COUNT = 17;

interface StoryInput {
  /** Où en est le défilement, d'un chapitre à l'autre */
  progress: number;
  isPlaying: boolean;
  isReduced: boolean;
}

export type StoryFrame = ReturnType<StoryEngine["step"]>;

/** Visibilité d'un chapitre : 1 quand on y est, 0 à mi-chemin du suivant. */
function presenceOf(progress: number, chapter: number, margin: number) {
  return clamp((0.45 - Math.abs(progress - chapter)) / margin);
}

/** L'histoire : une seule ligne, que le défilement fait passer d'un dessin au suivant. */
export class StoryEngine {
  private layout: StageLayout;
  private rooms: Room[];
  private shapes: Record<number, LinePoint[]>;
  private line: LinePoint[] = [];
  private readonly elastic = new ElasticLine(POSE_LENGTH);
  private readonly flow: Spring;
  private readonly tipX = new Spring(0, 120, 19);
  private readonly tipY = new Spring(0, 120, 19);
  private readonly floods = [new Spring(1, 30, 10), new Spring(0, 30, 10)];
  private floodOrigins: Position[] = [
    [-195, 0],
    [40, 0],
  ];
  private floodedSide = 0;
  private lights: Spring[];
  private isTipPlaced = false;
  private chapter = 0;
  private phase = 0;
  private time = 0;
  private nudge = 0;
  private mouse: Position | null = null;
  private mouseTime = 0;

  constructor(layout: StageLayout, progress = 0) {
    this.layout = layout;
    this.rooms = roomsOf(layout.isSmall);
    this.shapes = shapesOf(this.rooms);
    this.lights = this.rooms.map(() => new Spring(0, 50, 11));
    this.flow = new Spring(progress, 46, 13.5);
  }

  resize(layout: StageLayout) {
    const hasOtherRooms = layout.isSmall !== this.layout.isSmall;
    this.layout = layout;
    if (hasOtherRooms) {
      this.rooms = roomsOf(layout.isSmall);
      this.shapes = shapesOf(this.rooms);
      this.lights = this.rooms.map(() => new Spring(0, 50, 11));
    }
  }

  jumpTo(progress: number) {
    this.flow.value = progress;
    this.flow.speed = 0;
    this.isTipPlaced = false;
  }

  pluck(x: number, y: number, pullX: number, pullY: number) {
    this.elastic.pluck(this.line, x, y, pullX, pullY, this.layout.isSmall ? 60 : 84);
  }

  follow(position: Position | null) {
    this.mouse = position;
    this.mouseTime = this.time;
  }

  step(seconds: number, { progress: target, isPlaying, isReduced }: StoryInput) {
    this.time += seconds;
    const progress = this.advance(seconds, target, isReduced);
    this.advancePhase(seconds, isPlaying, isReduced);
    this.nudge = this.nudgeAt(isReduced);

    const tip = this.moveTip(seconds, progress, isReduced);
    const drawingTime = isReduced ? 2 : this.time;
    this.line = this.lineAt(progress, tip, drawingTime, isReduced);
    if (!isReduced) {
      this.elastic.step(seconds);
    }

    const from = Math.min(LAST_CHAPTER - 1, Math.floor(progress));
    const wipe = ease(clamp((progress - from - 0.4) / 0.22));
    const { width, height, isSmall } = this.layout;
    const mark = placeOf(CHAPTER.mark, this.layout);
    const growth = ease(clamp((progress - 5.45) / 0.4));
    const closing = clamp((progress - 5.84) / 0.1);
    const settled = clamp((progress - 5.6) / 0.3);
    const thickness = mix(isSmall ? 5.5 : 9, 3.2 * mark.scale, growth);
    const landing = ease(clamp((progress - 5.4) / 0.42));

    return {
      progress,
      chapter: this.chapter,
      elapsed: this.phase / CHAPTERS[this.chapter].duration,
      background: CHAPTERS[wipe < 1 ? from : from + 1].background,
      ink: CHAPTERS[wipe < 1 ? from : from + 1].ink,
      wipe: {
        isRunning: wipe > 0 && wipe < 1,
        background: CHAPTERS[from + 1].background,
        ink: CHAPTERS[from + 1].ink,
        x: tip[0],
        y: tip[1],
        radius: wipe * Math.hypot(width, height),
      },
      line: {
        ...pathsOf(
          this.line.map(([x, y, pressure], index) => [
            x + this.elastic.x[index] * (1 - settled),
            y + this.elastic.y[index] * (1 - settled),
            pressure,
          ])
        ),
        hairWidth: isSmall ? 1.5 : 2.4,
        hairOpacity: 0.3 * (1 - growth),
        inkWidth: thickness,
        inkOpacity: 1 - closing,
        cap: growth > 0.6 ? ("butt" as const) : ("round" as const),
      },
      fills: CHAPTERS.slice(0, CHAPTER.mark).map((_, index) => this.fillAt(progress, index)),
      typedAmount: this.typedAmount(progress),
      floods: this.stepFloods(seconds, tip, isReduced),
      lights: this.stepLights(seconds, progress, tip, isReduced),
      devices: devicesOf(progress, this.time, this.nudge, this.layout),
      deviceOutline: 1 - clamp(1.25 - Math.abs(progress - 1) * 2.6),
      pressedKey: this.pressedKey(isPlaying),
      cables: {
        paths: cablesOf(progress, this.nudge, this.layout),
        opacity: 1 - clamp((progress - 0.04) / 0.13),
      },
      mark: {
        transform: transformOf(mark.x - 32 * mark.scale, mark.y - 32 * mark.scale, mark.scale),
        opacity: closing,
        screenOpacity: clamp((progress - 5.72) / 0.12) * (1 - closing),
      },
      pointer: {
        transform: transformOf(
          mix(tip[0] + this.elastic.x[POSE_LENGTH - 1], mark.x - 10.3 * mark.scale, landing),
          mix(tip[1] + this.elastic.y[POSE_LENGTH - 1], mark.y - 9.5 * mark.scale, landing),
          mix(isSmall ? 0.72 : 1, (1.33 * mark.scale) / POINTER_SCALE, landing) * POINTER_SCALE
        ),
        opacity: 1 - closing,
      },
      texts: CHAPTERS.map((_, index) => ({
        opacity: presenceOf(progress, index, 0.08),
        shift: isReduced ? 0 : (index - progress) * 46,
      })),
    };
  }

  private advance(seconds: number, target: number, isReduced: boolean) {
    const { flow } = this;
    flow.target = target;
    flow.step(seconds, isReduced);
    // Sans cet arrêt net, les textes bougeraient encore d'une fraction de pixel sous la souris
    if (Math.abs(target - flow.value) < 0.0008 && Math.abs(flow.speed) < 0.004) {
      flow.value = target;
    }
    return clamp(flow.value, 0, LAST_CHAPTER);
  }

  private advancePhase(seconds: number, isPlaying: boolean, isReduced: boolean) {
    const chapter = Math.round(clamp(this.flow.value, 0, LAST_CHAPTER));
    const { duration, still } = CHAPTERS[chapter];
    if (chapter !== this.chapter) {
      this.chapter = chapter;
      this.phase = 0;
    }
    if (isPlaying) {
      this.phase += seconds;
    } else if (isReduced) {
      this.phase = still;
    }
    if (this.phase > duration) {
      this.phase = 0;
    }
  }

  private nudgeAt(isReduced: boolean) {
    return this.chapter === CHAPTER.keep && !isReduced
      ? Math.sin((this.phase / CHAPTERS[CHAPTER.keep].duration) * Math.PI * 4) * 20
      : this.nudge * 0.9;
  }

  private moveTip(seconds: number, progress: number, isReduced: boolean): Position {
    const { tipX, tipY, layout, chapter, mouse } = this;
    const place = placeOf(chapter, layout);
    const [x, y] = cursorAt(chapter, this.phase, this.nudge, this.rooms);
    const isFollowing =
      mouse &&
      this.time - this.mouseTime < FOLLOW_SECONDS &&
      FOLLOWING_CHAPTERS.includes(chapter) &&
      progress < 5.4;
    const [targetX, targetY] = isFollowing
      ? mouse
      : [place.x + x * place.scale, place.y + y * place.scale];
    tipX.target = Math.min(targetX, layout.width - (layout.isSmall ? 30 : 54));
    tipY.target = targetY;
    if (!this.isTipPlaced) {
      tipX.value = tipX.target;
      tipY.value = tipY.target;
      this.isTipPlaced = true;
    }
    return [tipX.step(seconds, isReduced), tipY.step(seconds, isReduced)];
  }

  private lineAt(progress: number, tip: Position, time: number, isReduced: boolean) {
    const from = Math.min(LAST_CHAPTER - 1, Math.floor(progress));
    const amount = clamp((progress - from - 0.27) / 0.46);
    const pose = (chapter: number) =>
      poseOf(this.shapes[chapter] ?? tangleAt(time), {
        chapter,
        place: placeOf(chapter, this.layout),
        tip,
        time,
        nudge: this.nudge,
        isReduced,
      });
    if (amount === 0) {
      return pose(from);
    }
    if (amount === 1) {
      return pose(from + 1);
    }
    return mixPoses(pose(from), pose(from + 1), amount, progress, this.layout.isSmall ? 16 : 34);
  }

  private fillAt(progress: number, chapter: number) {
    const { x, y, scale } = placeOf(chapter, this.layout);
    const opacity =
      presenceOf(progress, chapter, 0.16) * clamp((0.44 - Math.abs(progress - chapter)) / 0.14);
    const isTangle = chapter === CHAPTER.tangle;
    return {
      opacity,
      transform: transformOf(
        x,
        y,
        isTangle ? scale * (1 + Math.sin(this.time * 0.9) * 0.02) : scale,
        isTangle ? Math.sin(this.time * 0.4) * 5 : 0
      ),
    };
  }

  private typedAmount(progress: number) {
    if (this.chapter === CHAPTER.here) {
      return clamp(this.phase / 4.6);
    }
    return progress > CHAPTER.here ? 1 : 0;
  }

  private pressedKey(isPlaying: boolean) {
    const count = Math.floor(this.phase * KEYS_PER_SECOND);
    const isDown = (this.phase * KEYS_PER_SECOND) % 1 < 0.6;
    return this.chapter === CHAPTER.keep && isPlaying && isDown ? (count * 7 + 3) % KEY_COUNT : -1;
  }

  /** Une couleur par écran, versée depuis le bord où le curseur entre. */
  private stepFloods(seconds: number, [tipX, tipY]: Position, isReduced: boolean) {
    const { x, y, scale } = placeOf(CHAPTER.there, this.layout);
    const side = tipX < x ? 0 : 1;
    if (this.chapter === CHAPTER.there && side !== this.floodedSide) {
      const edge: Position = [side ? 40 : -40, (tipY - y) / scale];
      this.floodedSide = side;
      this.floodOrigins = [edge, edge];
    }
    return this.floods.map((flood, index) => {
      flood.target = index === this.floodedSide ? 1 : 0;
      const [originX, originY] = this.floodOrigins[index];
      return {
        x: originX,
        y: originY,
        radius: Math.max(0, flood.step(seconds, isReduced)) * FLOOD_RADIUS,
      };
    });
  }

  private stepLights(seconds: number, progress: number, [tipX]: Position, isReduced: boolean) {
    const { x, scale } = placeOf(CHAPTER.evening, this.layout);
    const localX = (tipX - x) / scale;
    const last = this.rooms.length - 1;
    const isActive = this.chapter === CHAPTER.evening || progress > 4.4;
    return this.rooms.map((room, index) => {
      const light = this.lights[index];
      if (isActive) {
        const isAfterLeft = index === 0 || localX > room.left - 8;
        const isBeforeRight = index === last || localX < room.right + 6;
        light.target = isAfterLeft && isBeforeRight ? 1 : 0;
      }
      return { ...room, opacity: clamp(light.step(seconds, isReduced)) };
    });
  }
}
