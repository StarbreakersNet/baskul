import { describe, expect, it } from "vitest";
import { shortDuration } from "@/utils/duration";

const MINUTE_MS = 60_000;

describe("shortDuration", () => {
  it("donne les minutes, puis les heures", () => {
    expect(shortDuration(42 * MINUTE_MS)).toBe("42 min");
    expect(shortDuration(185 * MINUTE_MS)).toBe("3 h 05");
  });

  it("reste à zéro quand les horloges ne sont pas d'accord", () => {
    expect(shortDuration(-5000)).toBe("0 min");
  });

  it("ne dit rien à partir d'un jour", () => {
    expect(shortDuration(24 * 60 * MINUTE_MS)).toBeNull();
  });
});
