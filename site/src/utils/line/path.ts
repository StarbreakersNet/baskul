/** Un point du dessin : x, y, et la pression de la plume, 0 quand elle se lève entre deux morceaux. */
export type LinePoint = [x: number, y: number, pressure: number];

type Position = [x: number, y: number];

const CURVE_STEPS = 24;

function parseCommands(path: string) {
  return [...path.matchAll(/([MLHVQCc])([^MLHVQCc]*)/g)].map(([, name, rest]) => ({
    name,
    values: (rest.match(/-?\d*\.?\d+/g) ?? []).map(Number),
  }));
}

function curveOf(points: Position[]): Position[] {
  return Array.from({ length: CURVE_STEPS }, (_, index) => {
    const amount = (index + 1) / CURVE_STEPS;
    let level = points;
    while (level.length > 1) {
      level = level
        .slice(1)
        .map(([x, y], rank) => [
          level[rank][0] + (x - level[rank][0]) * amount,
          level[rank][1] + (y - level[rank][1]) * amount,
        ]);
    }
    return level[0];
  });
}

function pairsOf(values: number[], [originX, originY]: Position): Position[] {
  return Array.from({ length: values.length / 2 }, (_, index) => [
    values[index * 2] + originX,
    values[index * 2 + 1] + originY,
  ]);
}

/** Les morceaux d'un tracé SVG, en lignes brisées. Commandes admises : M L H V Q C c. */
function flattenPath(path: string) {
  const strokes: Position[][] = [];
  let pen: Position = [0, 0];

  function follow(points: Position[]) {
    strokes[strokes.length - 1].push(...points);
    pen = points[points.length - 1];
  }

  function followCurves(points: Position[], degree: number) {
    for (let index = 0; index < points.length; index += degree) {
      follow(curveOf([pen, ...points.slice(index, index + degree)]));
    }
  }

  for (const { name, values } of parseCommands(path)) {
    switch (name) {
      case "M":
        strokes.push([]);
        follow(pairsOf(values, [0, 0]));
        break;
      case "L":
        follow(pairsOf(values, [0, 0]));
        break;
      case "H":
        follow([[values[0], pen[1]]]);
        break;
      case "V":
        follow([[pen[0], values[0]]]);
        break;
      case "Q":
        followCurves(pairsOf(values, [0, 0]), 2);
        break;
      case "C":
        followCurves(pairsOf(values, [0, 0]), 3);
        break;
      default:
        for (let index = 0; index < values.length; index += 6) {
          followCurves(pairsOf(values.slice(index, index + 6), pen), 3);
        }
    }
  }
  return strokes;
}

function lengthsOf(points: Position[]) {
  let total = 0;
  return points.map(([x, y], index) => {
    const [previousX, previousY] = points[Math.max(0, index - 1)];
    total += Math.hypot(x - previousX, y - previousY);
    return total;
  });
}

function sampleStroke(points: Position[], step: number): LinePoint[] {
  const lengths = lengthsOf(points);
  const total = lengths[lengths.length - 1];
  const count = Math.max(1, Math.round(total / step));
  let next = 1;
  return Array.from({ length: count + 1 }, (_, index) => {
    const length = (total * index) / count;
    while (next < points.length - 1 && lengths[next] < length) {
      next += 1;
    }
    const span = lengths[next] - lengths[next - 1] || 1;
    const amount = Math.min(1, Math.max(0, (length - lengths[next - 1]) / span));
    const [fromX, fromY] = points[next - 1];
    const [toX, toY] = points[next];
    return [fromX + (toX - fromX) * amount, fromY + (toY - fromY) * amount, index ? 1 : 0];
  });
}

/** Suit un tracé SVG et rend un point tous les `step` pixels. */
export function samplePath(path: string, step = 4): LinePoint[] {
  return flattenPath(path).flatMap(stroke => sampleStroke(stroke, step));
}
