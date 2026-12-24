import { describe, expect, it } from "vitest";
import { answerLine, codeLine, COMBOS, GOODS, keysLine, messageLine } from "@/utils/line/demos";
import { drawLine, fitLine, LINE_LENGTH } from "@/utils/line/drawing";
import { LineMorph } from "@/utils/line/lineMorph";
import { samplePath } from "@/utils/line/path";
import { spell } from "@/utils/line/writing";

describe("tracé SVG", () => {
  it("suit les droites, et lève la plume entre deux morceaux", () => {
    const points = samplePath("M0 0H8V4M20 0L20 8", 4);
    expect(points).toEqual([
      [0, 0, 0],
      [4, 0, 1],
      [8, 0, 1],
      [8, 4, 1],
      [20, 0, 0],
      [20, 4, 1],
      [20, 8, 1],
    ]);
  });

  it("finit une courbe sur son dernier point, en absolu comme en relatif", () => {
    const last = (path: string) => samplePath(path).at(-1);
    expect(last("M0 0C0 10 10 10 10 0")).toEqual([10, 0, 1]);
    expect(last("M5 5c0 10 10 10 10 0")).toEqual([15, 5, 1]);
    expect(last("M0 0Q10 0 10 10")).toEqual([10, 10, 1]);
  });
});

describe("dessins", () => {
  it("ont tous le même nombre de points, pour passer de l'un à l'autre", () => {
    const lines = [
      codeLine("012345"),
      codeLine("678901"),
      messageLine("Où ça ?").line,
      ...GOODS,
      ...COMBOS.map(keysLine),
      ...COMBOS.map(answerLine),
    ];
    for (const line of lines) {
      expect(line).toHaveLength(LINE_LENGTH);
      expect(line.flat().every(Number.isFinite)).toBe(true);
    }
  });

  it("gardent leurs deux extrémités", () => {
    const line = fitLine(samplePath("M0 0H100V50"));
    expect(line[0].slice(0, 2)).toEqual([0, 0]);
    expect(drawLine(line).end).toEqual([100, 50]);
  });

  it("changent d'un coup quand les animations sont réduites", () => {
    const goal = codeLine("111111");
    const morph = new LineMorph(codeLine("000000"));
    morph.moveTo(goal);
    morph.step(0.016, true);
    expect(morph.points.map(([x]) => x)).toEqual(goal.map(([x]) => x));
  });
});

describe("écriture", () => {
  it("un accent n'élargit pas le mot", () => {
    expect(spell("prêt").width).toBe(spell("pret").width);
    expect(spell("prêt").points.length).toBeGreaterThan(spell("pret").points.length);
  });

  it("un signe sans dessin laisse un blanc", () => {
    expect(spell("a€b").width).toBeGreaterThan(spell("ab").width);
    expect(spell("a€b").points).toHaveLength(spell("ab").points.length);
  });

  it("un message vide reste dessinable", () => {
    expect(messageLine("").line).toHaveLength(LINE_LENGTH);
  });
});
