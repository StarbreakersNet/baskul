import { describe, expect, it } from "vitest";
import { CHAPTERS, LAST_CHAPTER } from "@/utils/story/chapters";
import { DEFAULT_LAYOUT, type StageLayout } from "@/utils/story/layout";
import { StoryEngine } from "@/utils/story/storyEngine";

const SMALL_LAYOUT: StageLayout = {
  width: 390,
  height: 800,
  isSmall: true,
  gaps: CHAPTERS.map(() => ({ top: 70, bottom: 480 })),
};

function frameAt(progress: number, layout = DEFAULT_LAYOUT, isReduced = true) {
  const engine = new StoryEngine(layout, progress);
  return engine.step(0.016, { progress, isPlaying: !isReduced, isReduced });
}

describe("histoire", () => {
  it("montre un seul texte par chapitre", () => {
    for (const index of CHAPTERS.keys()) {
      const visible = frameAt(index).texts.flatMap(({ opacity }, rank) => (opacity ? [rank] : []));
      expect(visible).toEqual([index]);
    }
  });

  it("se dessine partout, sur un grand et sur un petit écran", () => {
    for (const layout of [DEFAULT_LAYOUT, SMALL_LAYOUT]) {
      for (let progress = 0; progress <= LAST_CHAPTER; progress += 0.05) {
        expect(JSON.stringify(frameAt(progress, layout, false))).not.toMatch(/NaN|null|undefined/);
      }
    }
  });

  it("finit sur le logo, sans la ligne ni le curseur", () => {
    const { mark, line, pointer } = frameAt(LAST_CHAPTER);
    expect([mark.opacity, line.inkOpacity, pointer.opacity]).toEqual([1, 0, 0]);
  });

  it("garde un clavier et une souris jusqu'au café", () => {
    const shown = (progress: number) =>
      frameAt(progress).devices.filter(({ opacity }) => opacity > 0).length;
    expect([0, 1, 2, 3, 4].map(shown)).toEqual([4, 2, 2, 2, 0]);
  });
});
