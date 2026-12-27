<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef } from "vue";
import ActionButton from "@/components/ActionButton.vue";
import AutoplayToggle from "@/components/AutoplayToggle.vue";
import SiteNav from "@/components/SiteNav.vue";
import StoryWorld from "@/components/StoryWorld.vue";
import { useAnimation } from "@/composables/useAnimation";
import { usePlayback } from "@/composables/usePlayback";
import { useSite } from "@/composables/useSite";
import { REPOSITORY_URL } from "@/utils/links";
import { clamp } from "@/utils/math";
import { LAST_CHAPTER } from "@/utils/story/chapters";
import { DEFAULT_LAYOUT, type StageLayout } from "@/utils/story/layout";
import { StoryEngine } from "@/utils/story/storyEngine";

/** En dessous, le texte passe sous le dessin sur une seule colonne : même seuil que $narrow */
const NARROW_WIDTH = 900;
const EVENING_PROGRESS = 4.5;

const { text } = useSite();

const journeyRef = useTemplateRef("journeyRef");
const stageRef = useTemplateRef("stageRef");
const chapterTextRef = useTemplateRef<HTMLElement[]>("chapterTextRef");
const heroRef = useTemplateRef("heroRef");

const { isPlaying, isReduced } = usePlayback();
const engine = new StoryEngine(DEFAULT_LAYOUT);
const layout = ref(DEFAULT_LAYOUT);
const frame = shallowRef(engine.step(0, { progress: 0, isPlaying: false, isReduced: false }));
let resizeObserver: ResizeObserver | undefined;

function scrollProgress(journey: HTMLElement) {
  const distance = Math.max(1, journey.offsetHeight - layout.value.height);
  return clamp(-journey.getBoundingClientRect().top / distance) * LAST_CHAPTER;
}

/** La place laissée au dessin, au-dessus du texte de chaque chapitre. */
function gapsOf(isSmall: boolean): StageLayout["gaps"] {
  const texts = [heroRef.value, ...(chapterTextRef.value ?? [])];
  return texts.map((element, index) => ({
    top: index ? (isSmall ? 70 : 46) : isSmall ? 84 : 92,
    bottom: (element?.offsetTop ?? 0) - (isSmall ? 22 : 30),
  }));
}

function measure() {
  if (stageRef.value) {
    const { clientWidth: width, clientHeight: height } = stageRef.value;
    const isSmall = width <= NARROW_WIDTH;
    layout.value = { width, height, isSmall, gaps: gapsOf(isSmall) };
    engine.resize(layout.value);
  }
}

function draw(seconds: number) {
  if (journeyRef.value) {
    frame.value = engine.step(seconds, {
      progress: scrollProgress(journeyRef.value),
      isPlaying: isPlaying.value,
      isReduced: isReduced.value,
    });
  }
}

function textStyle(index: number) {
  const { opacity, shift } = frame.value.texts[index];
  return {
    opacity,
    visibility: opacity ? undefined : ("hidden" as const),
    transform: `translateY(${shift.toFixed(2)}px)`,
  };
}

function positionIn(event: PointerEvent): [number, number] {
  const { left, top } = (event.currentTarget as HTMLElement).getBoundingClientRect();
  return [event.clientX - left, event.clientY - top];
}

function isOverControl(event: PointerEvent) {
  return event.target instanceof Element && Boolean(event.target.closest("a, button"));
}

function handlePointerMove(event: PointerEvent) {
  const hasMoved = event.movementX !== 0 || event.movementY !== 0;
  if (event.pointerType !== "touch" && hasMoved) {
    const position = positionIn(event);
    if (!isReduced.value) {
      engine.pluck(...position, event.movementX, event.movementY);
    }
    if (!isOverControl(event)) {
      engine.follow(position);
    }
  }
}

function handlePointerDown(event: PointerEvent) {
  if (event.pointerType === "touch" && !isReduced.value) {
    engine.pluck(...positionIn(event), 0, 46);
  }
}

useAnimation(stageRef, draw);

onMounted(async () => {
  measure();
  if (journeyRef.value && stageRef.value) {
    engine.jumpTo(scrollProgress(journeyRef.value));
    resizeObserver = new ResizeObserver(measure);
    resizeObserver.observe(stageRef.value);
  }
  draw(0);
  await document.fonts.ready;
  measure();
});

onBeforeUnmount(() => resizeObserver?.disconnect());
</script>

<template>
  <section ref="journeyRef" class="story-journey">
    <div
      ref="stageRef"
      class="story-journey-stage"
      :style="{ background: frame.background }"
      @pointermove="handlePointerMove($event)"
      @pointerdown="handlePointerDown($event)"
      @pointerleave="engine.follow(null)">
      <story-world :frame="frame" :width="layout.width" :height="layout.height" />

      <site-nav
        class="story-journey-nav"
        :style="{
          opacity: 1 - Math.min(1, frame.progress * 3),
          visibility: frame.progress > 0.33 ? 'hidden' : undefined,
        }" />

      <autoplay-toggle
        v-model="isPlaying"
        class="story-journey-toggle"
        :class="{
          'story-journey-toggle--shown': frame.progress > 0.55,
          'story-journey-toggle--night': frame.progress > EVENING_PROGRESS,
        }"
        :elapsed="frame.elapsed" />

      <div
        class="story-journey-chapter"
        :inert="frame.texts[0].opacity < 0.5"
        :style="textStyle(0)">
        <div ref="heroRef" class="story-journey-text">
          <h1>
            <span v-for="line in text.hero.title" :key="line" class="story-journey-title-line">
              {{ line }}
            </span>
          </h1>
          <div>
            <p>{{ text.hero.text }}</p>
            <div class="story-journey-controls">
              <action-button href="#download">{{ text.hero.download }}</action-button>
              <action-button tone="outline" :href="REPOSITORY_URL">
                {{ text.hero.code }}
              </action-button>
              <autoplay-toggle v-model="isPlaying" :elapsed="frame.elapsed" />
            </div>
          </div>
        </div>
      </div>

      <div
        v-for="(chapter, index) in text.chapters"
        :key="chapter.title"
        class="story-journey-chapter"
        :class="{ 'story-journey-chapter--night': index > 3 }"
        :inert="frame.texts[index + 1].opacity < 0.5"
        :style="textStyle(index + 1)">
        <div ref="chapterTextRef" class="story-journey-text">
          <h2 class="story-journey-title">{{ chapter.title }}</h2>
          <p>{{ chapter.text }}</p>
        </div>
      </div>
    </div>
  </section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.story-journey {
  position: relative;
  height: calc(100vh + 6 * 105vh);
}

.story-journey-stage {
  position: sticky;
  top: 0;
  height: 100vh;
  height: 100svh;
  overflow: clip;
  isolation: isolate;
}

.story-journey-nav {
  position: absolute;
  inset: 0 0 auto;
  z-index: 3;
}

.story-journey-toggle {
  position: absolute;
  top: 24px;
  right: variables.$gutter;
  z-index: 2;
  visibility: hidden;
  opacity: 0;
  transition:
    opacity 0.3s,
    visibility 0.3s,
    background 0.25s;
}

.story-journey-toggle--shown {
  visibility: visible;
  opacity: 1;
}

.story-journey-toggle--night {
  color: #fff;
}

.story-journey-chapter {
  position: absolute;
  inset: 0;
  z-index: 1;
  display: flex;
  align-items: flex-end;
  padding-bottom: clamp(60px, 10vh, 96px);
  pointer-events: none;

  :deep(a),
  :deep(button) {
    pointer-events: auto;
  }

  &[inert] :deep(*) {
    pointer-events: none;
  }

  p {
    font-size: 20px;
  }
}

.story-journey-chapter--night {
  color: #fff;
}

.story-journey-text {
  @include mixins.page;

  display: grid;
  grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
  gap: 0 variables.$column-gap;
  align-items: end;
}

.story-journey-title {
  max-width: 11em;
  font-size: clamp(36px, 5.2vw, 78px);
}

.story-journey-title-line {
  display: block;
}

.story-journey-controls {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  align-items: center;
  margin-top: 18px;
}

@media (max-width: variables.$narrow) {
  .story-journey-chapter {
    padding-bottom: 48px;

    p {
      margin-top: 12px;
      font-size: 17px;
      line-height: 1.45;
    }
  }

  .story-journey-text {
    grid-template-columns: minmax(0, 1fr);
  }

  .story-journey-title {
    font-size: 38px;
  }

  .story-journey-controls {
    gap: 9px;
    margin-top: 14px;

    .action-button {
      padding-inline: 17px;
    }
  }
}

@media (max-width: variables.$narrow) and (max-height: 740px) {
  .story-journey-chapter {
    padding-bottom: 36px;

    h1 {
      font-size: 33px;
    }

    p {
      margin-top: 8px;
      font-size: 16px;
      line-height: 1.38;
    }
  }

  .story-journey-title {
    font-size: 32px;
  }

  .story-journey-controls {
    margin-top: 10px;
  }
}
</style>
