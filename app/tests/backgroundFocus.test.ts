import { describe, expect, it } from "vitest";
import { lightDot, moveFocus } from "@/utils/backgroundFocus";
import type { DotInput } from "@/utils/backgroundPatterns";

const DOT = { size: 0.2, tone: 0.5, alpha: 0.7 };
const FOCUS = { x: 0, y: 0, heat: 0 };

function at(x: number): DotInput {
  return { x, y: 0, t: 0, now: 0, spacing: 6, isDark: true, origin: null };
}

describe("lueur du fond", () => {
  it("glisse vers l'écran actif sans le dépasser, s'avive puis retombe", () => {
    const target = { x: 400, y: 0 };
    let focus = moveFocus(FOCUS, target, 0.04);
    expect(focus.x).toBeGreaterThan(0);
    expect(focus.x).toBeLessThan(400);
    expect(focus.heat).toBeGreaterThan(0);
    for (let i = 0; i < 200; i++) {
      focus = moveFocus(focus, target, 0.04);
      expect(focus.x).toBeLessThanOrEqual(400);
    }
    expect(focus.x).toBeCloseTo(400, 0);
    expect(focus.heat).toBeLessThan(0.05);
  });

  it("avive les points proches et estompe les autres", () => {
    const near = lightDot(DOT, at(0), FOCUS);
    const far = lightDot(DOT, at(1200), FOCUS);
    expect(near.alpha).toBeGreaterThan(far.alpha);
    expect(near.size).toBeGreaterThan(far.size);
    expect(near.glow).toBeGreaterThan(far.glow);
    expect(far.alpha).toBeGreaterThan(0);
  });

  it("reste dans les bornes au plus fort d'une bascule", () => {
    const dot = lightDot({ size: 0.25, tone: 1, alpha: 1 }, at(0), { ...FOCUS, heat: 1 });
    expect(dot.alpha).toBeLessThanOrEqual(1);
    expect(dot.glow).toBeLessThanOrEqual(1);
    expect(dot.tone).toBeLessThanOrEqual(1);
  });
});
