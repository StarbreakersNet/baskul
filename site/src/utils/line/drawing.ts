import { clamp, mix } from "@/utils/math";
import type { LinePoint } from "@/utils/line/path";

/** Tous les dessins ont ce nombre de points : c'est ce qui permet de passer de l'un à l'autre. */
export const LINE_LENGTH = 640;

/** Part de la longueur donnée à un trajet plume levée. */
const LIFTED_WEIGHT = 0.3;

const DRAWN_PRESSURE = 0.5;

export type Warp = (point: LinePoint, amount: number) => LinePoint;

export interface DrawnLine {
  /** Tout le parcours, levées comprises */
  hair: string;
  /** Seulement ce qui est dessiné */
  ink: string;
  end: [x: number, y: number];
}

export function moveLine(points: LinePoint[], x: number, y: number, scale = 1): LinePoint[] {
  return points.map(([pointX, pointY, pressure]) => [
    pointX * scale + x,
    pointY * scale + y,
    pressure,
  ]);
}

/** Ramène un tracé à LINE_LENGTH points, répartis sur sa longueur. */
export function fitLine(points: LinePoint[]): LinePoint[] {
  let total = 0;
  const lengths = points.map(([x, y, pressure], index) => {
    if (index) {
      const [previousX, previousY] = points[index - 1];
      const length = Math.hypot(x - previousX, y - previousY);
      total += length * (pressure ? 1 : LIFTED_WEIGHT) + 0.01;
    }
    return total;
  });
  let next = 1;
  return Array.from({ length: LINE_LENGTH }, (_, index) => {
    const length = (total * index) / (LINE_LENGTH - 1);
    while (next < points.length - 1 && lengths[next] < length) {
      next += 1;
    }
    const [fromX, fromY] = points[next - 1];
    const [toX, toY, pressure] = points[next];
    const amount = clamp((length - lengths[next - 1]) / (lengths[next] - lengths[next - 1]));
    return [mix(fromX, toX, amount), mix(fromY, toY, amount), pressure];
  });
}

export function pathsOf(points: LinePoint[]) {
  let hair = "";
  let ink = "";
  let wasDrawn = false;
  for (const [index, [x, y, pressure]] of points.entries()) {
    const position = `${x.toFixed(1)} ${y.toFixed(1)}`;
    const isDrawn = pressure > DRAWN_PRESSURE;
    hair += (index ? "L" : "M") + position;
    ink += (isDrawn && wasDrawn ? "L" : "M") + position;
    wasDrawn = isDrawn;
  }
  return { hair, ink };
}

/** Le dessin dans son cadre : la ligne y entre par la gauche, à la hauteur de son premier point. */
export function drawLine(points: LinePoint[], warp?: Warp): DrawnLine {
  const drawn = warp
    ? points.map((point, index) => warp(point, index / (points.length - 1)))
    : points;
  const [firstX, firstY] = drawn[0];
  const [lastX, lastY] = drawn[drawn.length - 1];
  const lead: LinePoint[] = [
    [firstX - 3000, firstY, 1],
    [firstX, firstY, 1],
  ];
  return { ...pathsOf([...lead, ...drawn.slice(1)]), end: [lastX, lastY] };
}
