import { describe, expect, it } from "vitest";
import { deskBounds, deskEdges, placeAll } from "@/utils/desk";
import type { DeskMachine } from "@/types/Scene";

function machine(key: string, x: number, y: number, isOnline = true): DeskMachine {
  return { key, name: key, detail: "", x, y, isOnline, target: null };
}

describe("deskBounds", () => {
  it("couvre toutes les machines, même à gauche et au-dessus de la principale", () => {
    expect(deskBounds([machine("a", 0, 0), machine("b", -1, 0), machine("c", 0, -2)])).toEqual({
      x0: -1,
      y0: -2,
      columns: 2,
      rows: 3,
    });
  });
});

describe("deskEdges", () => {
  it("donne le bord commun de deux voisines, une seule fois", () => {
    expect(deskEdges([machine("a", 0, 0), machine("b", 1, 0)])).toEqual([
      { key: "a|b", x: 1, y: 0.5, isVertical: true, isOpen: true },
    ]);
  });

  it("ferme le bord vers une machine hors ligne", () => {
    const [edge] = deskEdges([machine("a", 0, 0), machine("b", 0, 1, false)]);
    expect(edge).toMatchObject({ x: 0.5, y: 1, isVertical: false, isOpen: false });
  });

  it("ne relie pas deux machines en diagonale", () => {
    expect(deskEdges([machine("a", 0, 0), machine("b", 1, 1)])).toEqual([]);
  });
});

describe("placeAll", () => {
  it("ajoute à droite les machines connectées qui manquent à la grille", () => {
    const placed = placeAll([{ name: "a", x: 1, y: 0 }], ["a", "b", "c"]);
    expect(placed).toEqual([
      { name: "a", x: 1, y: 0 },
      { name: "b", x: 2, y: 0 },
      { name: "c", x: 3, y: 0 },
    ]);
  });
});
