<script setup lang="ts">
import { computed, ref, shallowRef, useTemplateRef } from "vue";
import ActionButton from "@/components/ActionButton.vue";
import AutoplayToggle from "@/components/AutoplayToggle.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import LineDrawing from "@/components/LineDrawing.vue";
import PointerShape from "@/components/PointerShape.vue";
import SwapLabel from "@/components/SwapLabel.vue";
import { useDemo } from "@/composables/useDemo";
import { useSite } from "@/composables/useSite";
import { INK, WHITE } from "@/utils/colors";
import { answerLine, COMBOS, keysLine } from "@/utils/line/demos";
import { drawLine } from "@/utils/line/drawing";
import { LineMorph } from "@/utils/line/lineMorph";
import { clamp } from "@/utils/math";

const KEY_TRAVEL = 12;
const ACCENT_SECOND = 0.7;
const LETTER_SECOND = 1.5;
const KEY_X = [-203, 37];

const { text } = useSite();

const drawingRef = useTemplateRef("drawingRef");

const combo = ref(0);
const isAnswered = ref(false);
const pressed = shallowRef([0, 0]);
const morph = new LineMorph(keysLine(COMBOS[0]));
const line = shallowRef(drawLine(morph.points));

const nextCombo = computed(() => (combo.value + 1) % COMBOS.length);
const labels = computed(() =>
  COMBOS.map(({ accentKey, letter }) =>
    text.accents.press.replace("{accent}", accentKey).replace("{letter}", letter)
  )
);

function pressAt(phase: number, second: number) {
  return KEY_TRAVEL * clamp(1 - Math.abs(phase - second) / 0.18);
}

function typeNext() {
  combo.value = nextCombo.value;
  isAnswered.value = false;
  morph.moveTo(keysLine(COMBOS[combo.value]));
}

function showAnswer(isShown: boolean) {
  if (isShown !== isAnswered.value) {
    isAnswered.value = isShown;
    morph.moveTo(isShown ? answerLine(COMBOS[combo.value]) : keysLine(COMBOS[combo.value]));
  }
}

/** La ligne s'enfonce avec la touche qu'elle dessine. */
function keyShift(x: number) {
  if (isAnswered.value || x >= 222) {
    return 0;
  }
  return pressed.value[x < 0 ? 0 : 1];
}

const { isPlaying, elapsed, restart } = useDemo(drawingRef, {
  duration: 6,
  still: 4,
  draw({ phase, seconds, isReduced }) {
    showAnswer(phase > 2.3 && phase < 5.9);
    pressed.value = [pressAt(phase, ACCENT_SECOND), pressAt(phase, LETTER_SECOND)];
    morph.step(seconds, isReduced);
    line.value = drawLine(morph.points, ([x, y, pressure]) => [x, y + keyShift(x), pressure]);
  },
  finish: typeNext,
});

function skipToNext() {
  typeNext();
  restart();
}
</script>

<template>
  <feature-section thread-side="right">
    <div class="accent-section-columns">
      <div class="accent-section-panel">
        <svg
          ref="drawingRef"
          class="accent-section-drawing"
          viewBox="-330 -170 680 330"
          role="img"
          :aria-label="text.accents.drawing">
          <g
            class="accent-section-layer"
            :class="{ 'accent-section-layer--hidden': isAnswered }"
            :fill="WHITE">
            <rect
              v-for="(x, index) in KEY_X"
              :key="x"
              :x="x"
              :y="-83 + pressed[index]"
              width="190"
              height="190"
              rx="22" />
          </g>
          <rect
            class="accent-section-layer"
            :class="{ 'accent-section-layer--hidden': !isAnswered }"
            x="-178"
            y="-132"
            width="380"
            height="240"
            rx="22"
            :fill="WHITE" />
          <line-drawing :line="line" :color="INK" />
          <pointer-shape :x="line.end[0]" :y="line.end[1]" />
        </svg>
      </div>
      <div class="accent-section-text">
        <h2>{{ text.accents.title }}</h2>
        <p v-for="paragraph in text.accents.paragraphs" :key="paragraph">{{ paragraph }}</p>
        <div class="accent-section-controls">
          <action-button size="small" @click="skipToNext()">
            <swap-label :labels="labels" :current="nextCombo" />
          </action-button>
          <autoplay-toggle v-model="isPlaying" :elapsed="elapsed" />
        </div>
      </div>
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.accent-section-columns {
  @include mixins.columns(7fr, 5fr);
}

.accent-section-panel {
  @include mixins.panel;

  background: variables.$sun;
}

.accent-section-drawing {
  @include mixins.drawing;
}

.accent-section-layer {
  transition: opacity 0.35s;
}

.accent-section-layer--hidden {
  opacity: 0;
}

.accent-section-text p {
  margin-top: 12px;
}

.accent-section-text h2 + p {
  margin-top: 18px;
}

.accent-section-controls {
  @include mixins.controls;
}

@media (max-width: variables.$narrow) {
  .accent-section-panel {
    order: 2;
  }
}
</style>
