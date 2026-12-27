<script setup lang="ts">
import { computed, ref, shallowRef, useTemplateRef } from "vue";
import AutoplayToggle from "@/components/AutoplayToggle.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import LineDrawing from "@/components/LineDrawing.vue";
import PointerShape from "@/components/PointerShape.vue";
import SwapLabel from "@/components/SwapLabel.vue";
import { useDemo } from "@/composables/useDemo";
import { useSite } from "@/composables/useSite";
import { SUN } from "@/utils/colors";
import { cipherWarp, MAX_MESSAGE_LENGTH, messageLine } from "@/utils/line/demos";
import { drawLine } from "@/utils/line/drawing";
import { LineMorph } from "@/utils/line/lineMorph";

const { text } = useSite();

const drawingRef = useTemplateRef("drawingRef");

const message = ref(text.cipher.message);
const drawn = computed(() => messageLine(message.value.trim() || text.cipher.message));
const morph = new LineMorph(drawn.value.line);
const line = shallowRef(drawLine(morph.points));
const stage = ref(0);
const bob = shallowRef(0);

const viewBox = computed(() => {
  const { half } = drawn.value;
  return `${(-half - 60).toFixed(0)} -40 ${(half * 2 + 150).toFixed(0)} 200`;
});

function stageOf(phase: number) {
  if (phase < 1.7) {
    return 0;
  }
  return phase < 5.4 ? 1 : 2;
}

const { isPlaying, elapsed, restart } = useDemo(drawingRef, {
  duration: 8.2,
  still: 0.5,
  draw({ phase, seconds, time, isReduced }) {
    stage.value = stageOf(phase);
    morph.step(seconds, isReduced);
    line.value = drawLine(morph.points, cipherWarp(phase, time, drawn.value.half));
    bob.value = Math.sin(time * 2) * 3;
  },
});

function writeMessage() {
  morph.moveTo(drawn.value.line);
  restart();
}
</script>

<template>
  <feature-section id="encryption" class="cipher-section">
    <div class="cipher-section-heading">
      <h2>{{ text.cipher.title }}</h2>
      <p>{{ text.cipher.text }}</p>
    </div>
    <p class="cipher-section-stage">
      <swap-label :labels="text.cipher.stages" :current="stage" />
    </p>
    <svg
      ref="drawingRef"
      class="cipher-section-drawing"
      :viewBox="viewBox"
      role="img"
      :aria-label="text.cipher.drawing">
      <line-drawing :line="line" :color="SUN" />
      <pointer-shape :x="line.end[0] + 4" :y="line.end[1] + bob" />
    </svg>
    <div class="cipher-section-controls">
      <label class="cipher-section-label">
        {{ text.cipher.label }}
        <input
          v-model="message"
          class="cipher-section-input"
          :maxlength="MAX_MESSAGE_LENGTH"
          autocomplete="off"
          @input="writeMessage()" />
      </label>
      <autoplay-toggle v-model="isPlaying" :elapsed="elapsed" />
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.cipher-section {
  margin-block: variables.$section-gap;
  padding-block: clamp(80px, 13vh, 130px);
  overflow-x: clip;
  background: variables.$night;
  color: #fff;
}

.cipher-section-heading {
  @include mixins.columns;

  align-items: end;
}

.cipher-section-stage {
  max-width: none;
  margin: 44px 0 18px;
  font: 700 23px/1.3 variables.$title-font;
  text-align: center;
}

.cipher-section-drawing {
  @include mixins.drawing;

  max-height: 44vh;
}

.cipher-section-controls {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  align-items: end;
  margin-top: 34px;
}

.cipher-section-label {
  font-weight: 600;
}

.cipher-section-input {
  display: block;
  width: min(340px, 64vw);
  min-height: 54px;
  margin-top: 6px;
  padding: 0 18px;
  border: 2.5px solid #fff;
  border-radius: 14px;
  background: rgb(255 255 255 / 11%);
  color: #fff;
  font: 600 19px variables.$text-font;
}
</style>
