<script setup lang="ts">
import { computed, shallowRef, useTemplateRef } from "vue";
import ActionButton from "@/components/ActionButton.vue";
import AutoplayToggle from "@/components/AutoplayToggle.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import LineDrawing from "@/components/LineDrawing.vue";
import PointerShape from "@/components/PointerShape.vue";
import { useDemo } from "@/composables/useDemo";
import { useSite } from "@/composables/useSite";
import { INK, SUN, VIOLET } from "@/utils/colors";
import { codeLine, randomCode } from "@/utils/line/demos";
import { drawLine } from "@/utils/line/drawing";
import { LineMorph } from "@/utils/line/lineMorph";

const FIRST_CODE = "482061";
const VALID_SECONDS = 120;
const TRIES = [196, 224, 252];

const { text } = useSite();

const drawingRef = useTemplateRef("drawingRef");

const morph = new LineMorph(codeLine(FIRST_CODE));
const line = shallowRef(drawLine(morph.points));
const bob = shallowRef(0);
const secondsLeft = shallowRef(VALID_SECONDS);

const timeLeft = computed(() => {
  const seconds = String(secondsLeft.value % 60).padStart(2, "0");
  return `${Math.floor(secondsLeft.value / 60)}:${seconds}`;
});

function writeCode() {
  morph.moveTo(codeLine(randomCode()));
}

const { isPlaying, elapsed, restart } = useDemo(drawingRef, {
  duration: 7,
  still: 1,
  draw({ phase, seconds, isReduced }) {
    morph.step(seconds, isReduced);
    line.value = drawLine(morph.points);
    bob.value = Math.sin(phase * 2) * 2;
    secondsLeft.value = VALID_SECONDS - Math.floor(phase);
  },
  finish: writeCode,
});

function renewCode() {
  writeCode();
  restart();
}
</script>

<template>
  <feature-section id="pairing" class="pairing-section">
    <div class="pairing-section-columns">
      <div>
        <h2>{{ text.pairing.title }}</h2>
        <p v-for="paragraph in text.pairing.paragraphs" :key="paragraph">{{ paragraph }}</p>
        <div class="pairing-section-controls">
          <action-button size="small" @click="renewCode()">
            {{ text.pairing.button }}
          </action-button>
          <autoplay-toggle v-model="isPlaying" :elapsed="elapsed" />
        </div>
      </div>
      <div class="pairing-section-panel">
        <svg
          ref="drawingRef"
          class="pairing-section-drawing"
          viewBox="-350 -140 720 300"
          role="img"
          :aria-label="text.pairing.drawing">
          <rect
            x="-296"
            y="-104"
            width="600"
            height="230"
            rx="10"
            :fill="SUN"
            transform="rotate(-1.6)" />
          <text x="-262" y="102" font-size="25" :fill="INK">
            {{ text.pairing.valid }} {{ timeLeft }}
          </text>
          <text x="170" y="101" font-size="25" :fill="INK" text-anchor="end">
            {{ text.pairing.tries }}
          </text>
          <g fill="none" :stroke="INK" stroke-width="4">
            <circle v-for="x in TRIES" :key="x" :cx="x" cy="92" r="9" />
          </g>
          <line-drawing :line="line" :color="VIOLET" />
          <pointer-shape :x="line.end[0]" :y="line.end[1] + bob" />
        </svg>
      </div>
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.pairing-section {
  padding-top: clamp(100px, 16vh, 160px);

  p {
    margin-top: 12px;
  }

  h2 + p {
    margin-top: 18px;
  }
}

.pairing-section-columns {
  @include mixins.columns;
}

.pairing-section-controls {
  @include mixins.controls;
}

.pairing-section-panel {
  @include mixins.panel;

  background: variables.$peach;
}

.pairing-section-drawing {
  @include mixins.drawing;
}
</style>
