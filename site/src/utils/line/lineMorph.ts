import { LINE_LENGTH } from "@/utils/line/drawing";
import type { LinePoint } from "@/utils/line/path";
import { clamp } from "@/utils/math";

/** Au-delà de cette distance, un point ne reprend pas encore sa pression : il traverse le dessin. */
const LANDING_DISTANCE = 26;

/** Une ligne qui passe d'un dessin au suivant, en partant de son début. */
export class LineMorph {
  points: LinePoint[];
  private goal: LinePoint[];
  private age = Infinity;

  constructor(points: LinePoint[]) {
    this.goal = points;
    this.points = points.map(([x, y, pressure]) => [x, y, pressure]);
  }

  moveTo(points: LinePoint[]) {
    this.goal = points;
    this.age = 0;
  }

  step(seconds: number, isReduced: boolean) {
    this.age += seconds;
    for (const [index, point] of this.points.entries()) {
      const [x, y, pressure] = this.goal[index];
      const speed = 11 * clamp((this.age * 2.1 - index / LINE_LENGTH) * 5);
      const amount = isReduced ? 1 : 1 - Math.exp(-seconds * speed);
      point[0] += (x - point[0]) * amount;
      point[1] += (y - point[1]) * amount;
      if (amount > 0.02 && Math.abs(x - point[0]) < LANDING_DISTANCE) {
        point[2] = pressure;
      }
    }
  }
}
