<script setup lang="ts">
import { computed } from "vue";
import { useThemeVars } from "naive-ui";
import SceneCursor from "@/components/scene/SceneCursor.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import { useSceneColors } from "@/composables/useSceneColors";
import type { BaskulConfig } from "@/types/Config";

const { speed, scroll } = defineProps<{
  speed: number;
  scroll: BaskulConfig["scroll"];
}>();

const HAND_PERCENT = 26;
const MIN_PERCENT = 6;
const MAX_PERCENT = 84;
const LINE_PX = 13;
const SMOOTH_LINES = { low: 2, medium: 4, high: 6 };
const MAX_NOTCH_PX = 78;
const PAGE_WIDTHS = [86, 70, 94, 58, 80, 90, 64, 76];
const PAGE_LINES = 40;

const themeVars = useThemeVars();
const colors = useSceneColors();

const cursorShare = computed(
  () => `${Math.min(MAX_PERCENT, Math.max(MIN_PERCENT, HAND_PERCENT * speed))}%`
);
const notchPx = computed(() => {
  // Une ligne d'une vraie page fait environ 20 px
  const lines = {
    lines: scroll.lines_per_notch,
    pixels: scroll.pixels_per_notch / 20,
    smooth: SMOOTH_LINES[scroll.smooth_speed],
  }[scroll.mode];
  return Math.min(MAX_NOTCH_PX, Math.max(2, lines * LINE_PX));
});
const pageStyle = computed(() => ({
  "--notch": `${scroll.invert_vertical ? notchPx.value : -notchPx.value}px`,
}));
</script>

<template>
  <scene-stage class="mouse-picture">
    <div class="mouse-half">
      <span class="mouse-caption">{{ $t("settings.mouse.pictureHand") }}</span>
      <span class="mouse-lane">
        <span class="mouse-run" :style="{ width: `${HAND_PERCENT}%` }">
          <span class="mouse-device" />
        </span>
      </span>
      <span class="mouse-caption">{{ $t("settings.mouse.pictureCursor") }}</span>
      <span class="mouse-lane">
        <span class="mouse-run" :style="{ width: cursorShare }">
          <scene-cursor class="mouse-cursor" :size="24" />
        </span>
      </span>
    </div>
    <div class="mouse-half mouse-half--scroll">
      <span class="mouse-wheel"><span class="mouse-notch" /></span>
      <span class="mouse-page">
        <span
          :key="scroll.mode"
          :class="['mouse-sheet', `mouse-sheet--${scroll.mode}`]"
          :style="pageStyle">
          <span
            v-for="line in PAGE_LINES"
            :key="line"
            :class="['mouse-line', { 'mouse-line--title': line % 8 === 1 }]"
            :style="{ width: `${PAGE_WIDTHS[line % PAGE_WIDTHS.length]}%` }" />
        </span>
      </span>
    </div>
  </scene-stage>
</template>

<style lang="scss" scoped>
.mouse-picture {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 24px;
  min-height: 176px;
  padding: 18px 22px;
}

.mouse-half {
  display: flex;
  flex-direction: column;
  gap: 6px;
  justify-content: center;
  min-width: 0;
}

.mouse-caption {
  color: v-bind("colors.muted");
  font-size: 12.5px;
}

.mouse-lane {
  position: relative;
  height: 42px;
}

// La traînée pointillée est aussi longue que le déplacement
.mouse-run {
  position: absolute;
  top: 0;
  left: 6px;
  height: 100%;
  transition: width 0.45s cubic-bezier(0.22, 0.9, 0.3, 1);

  &::before {
    content: "";
    position: absolute;
    top: 17px;
    right: 0;
    left: 0;
    height: 5px;
    background: radial-gradient(circle, v-bind("colors.accent") 2px, transparent 2.5px) left
      center / 11px 5px repeat-x;
    -webkit-mask-image: linear-gradient(90deg, transparent, #000);
    mask-image: linear-gradient(90deg, transparent, #000);
  }
}

.mouse-device {
  position: absolute;
  top: 3px;
  left: calc(100% + 4px);
  box-sizing: border-box;
  width: 22px;
  height: 34px;
  border: 2px solid v-bind("colors.accent");
  border-radius: 11px;
  background: v-bind("colors.surface");

  &::after {
    content: "";
    position: absolute;
    top: 5px;
    left: 8px;
    width: 2px;
    height: 7px;
    border-radius: 1px;
    background: v-bind("colors.accent");
  }
}

.mouse-cursor {
  position: absolute;
  top: 9px;
  left: calc(100% + 2px);
}

.mouse-half--scroll {
  flex-direction: row;
  gap: 18px;
  align-items: center;
}

.mouse-wheel {
  position: relative;
  flex: none;
  width: 16px;
  height: 46px;
  overflow: hidden;
  border: 2px solid v-bind("colors.accent");
  border-radius: 10px;
}

.mouse-notch {
  position: absolute;
  inset: -40px 0;
  background: repeating-linear-gradient(v-bind("colors.accent") 0 2px, transparent 2px 8px);
  animation: mouse-roll 3.6s infinite;
}

.mouse-page {
  position: relative;
  flex: 1;
  max-width: 220px;
  height: 132px;
  overflow: hidden;
  border: 1px solid v-bind("themeVars.borderColor");
  border-radius: 10px;
  background: v-bind("colors.surface");
}

.mouse-sheet {
  position: absolute;
  top: -180px;
  right: 12px;
  left: 12px;
  display: block;
  animation: mouse-scroll 3.6s infinite;
}

// Au cran : la page saute d'un bloc ; fluide : elle glisse
.mouse-sheet--lines,
.mouse-sheet--pixels {
  animation-timing-function: cubic-bezier(0.1, 0.95, 0.2, 1);
}

.mouse-sheet--smooth {
  animation-timing-function: cubic-bezier(0.4, 0, 0.2, 1);
}

.mouse-line {
  display: block;
  height: 5px;
  margin-bottom: 8px;
  border-radius: 3px;
  background: v-bind("colors.line");
}

.mouse-line--title {
  background: v-bind("colors.accent");
}

@keyframes mouse-scroll {
  0%,
  10% {
    transform: translateY(0);
  }

  26%,
  36% {
    transform: translateY(var(--notch));
  }

  52%,
  70% {
    transform: translateY(calc(var(--notch) * 2));
  }

  95%,
  100% {
    transform: translateY(0);
  }
}

@keyframes mouse-roll {
  0%,
  10% {
    transform: translateY(0);
  }

  26%,
  36% {
    transform: translateY(8px);
  }

  52%,
  70% {
    transform: translateY(16px);
  }

  95%,
  100% {
    transform: translateY(0);
  }
}

@media (prefers-reduced-motion: reduce) {
  .mouse-sheet,
  .mouse-notch {
    animation: none;
  }
}

@media (max-width: 560px) {
  .mouse-picture {
    grid-template-columns: 1fr;
  }
}
</style>
