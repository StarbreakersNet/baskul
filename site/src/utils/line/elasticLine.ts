import type { LinePoint } from "@/utils/line/path";
import { clamp } from "@/utils/math";

const TENSION = 1300;
const RETURN = 150;
const FRICTION = 7.5;
const MAX_OFFSET = 70;
const MAX_PULL = 40;
const PULL = 9;

/** Les écarts de la ligne à son dessin : la souris la pince, elle vibre et se recale. */
export class ElasticLine {
  readonly x: Float32Array;
  readonly y: Float32Array;
  private readonly speedX: Float32Array;
  private readonly speedY: Float32Array;

  constructor(length: number) {
    this.x = new Float32Array(length);
    this.y = new Float32Array(length);
    this.speedX = new Float32Array(length);
    this.speedY = new Float32Array(length);
  }

  pluck(points: LinePoint[], x: number, y: number, pullX: number, pullY: number, radius: number) {
    for (const [index, [pointX, pointY]] of points.entries()) {
      const distance = Math.hypot(pointX - x, pointY - y);
      if (distance < radius) {
        const force = (1 - distance / radius) * PULL;
        this.speedX[index] += clamp(pullX, -MAX_PULL, MAX_PULL) * force;
        this.speedY[index] += clamp(pullY, -MAX_PULL, MAX_PULL) * force;
      }
    }
  }

  step(seconds: number) {
    vibrate(this.x, this.speedX, seconds);
    vibrate(this.y, this.speedY, seconds);
  }
}

function vibrate(offsets: Float32Array, speeds: Float32Array, seconds: number) {
  const last = offsets.length - 1;
  for (let index = 0; index <= last; index += 1) {
    const offset = offsets[index];
    const neighbors = offsets[Math.max(0, index - 1)] + offsets[Math.min(last, index + 1)];
    const pull = (neighbors - 2 * offset) * TENSION - offset * RETURN - speeds[index] * FRICTION;
    speeds[index] += pull * seconds;
  }
  for (let index = 0; index <= last; index += 1) {
    offsets[index] = clamp(offsets[index] + speeds[index] * seconds, -MAX_OFFSET, MAX_OFFSET);
  }
}
