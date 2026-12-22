import { describe, expect, it } from "vitest";
import { DEFAULT_LAYOUT, parseButtonLayout } from "@/utils/windowButtons";

describe("parseButtonLayout", () => {
  it("place les boutons à droite par défaut", () => {
    expect(parseButtonLayout(DEFAULT_LAYOUT)).toEqual({
      left: [],
      right: ["minimize", "maximize", "close"],
    });
  });

  it("garde le côté et l'ordre du bureau", () => {
    expect(parseButtonLayout("close,minimize,maximize:")).toEqual({
      left: ["close", "minimize", "maximize"],
      right: [],
    });
    expect(parseButtonLayout("close:maximize")).toEqual({ left: ["close"], right: ["maximize"] });
  });

  it("ignore ce qui n'est pas un bouton de fenêtre", () => {
    expect(parseButtonLayout("appmenu:close")).toEqual({ left: [], right: ["close"] });
    expect(parseButtonLayout("icon, menu : spacer, minimize")).toEqual({
      left: [],
      right: ["minimize"],
    });
  });

  it("accepte un bureau sans bouton", () => {
    expect(parseButtonLayout("")).toEqual({ left: [], right: [] });
    expect(parseButtonLayout(":")).toEqual({ left: [], right: [] });
  });
});
