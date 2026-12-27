import { describe, expect, it } from "vitest";
import { bridgesOf, cellAt, centerOf, moveScreen, WIDE_GRID, type Cell } from "@/utils/screenGrid";

const CELLS: Cell[] = [
  [0, 0],
  [1, 0],
  [1, 1],
];

describe("grille des écrans", () => {
  it("un passage par bord commun, jamais en diagonale", () => {
    expect(bridgesOf(CELLS, -1)).toEqual([
      { x: 224, y: 125, isVertical: true },
      { x: 336, y: 250, isVertical: false },
    ]);
  });

  it("un écran tenu à la main n'a pas de passage", () => {
    expect(bridgesOf(CELLS, 1)).toEqual([]);
  });

  it("deux écrans échangent leurs places", () => {
    expect(moveScreen(CELLS, 0, [1, 1])).toEqual([
      [1, 1],
      [1, 0],
      [0, 0],
    ]);
  });

  it("un écran lâché dehors reste dans la grille", () => {
    expect(cellAt(-50, 9999, WIDE_GRID)).toEqual([0, 1]);
    expect(cellAt(...centerOf([3, 1]), WIDE_GRID)).toEqual([3, 1]);
  });
});
