<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef } from "vue";
import ActionButton from "@/components/ActionButton.vue";
import AutoplayToggle from "@/components/AutoplayToggle.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import LineDrawing from "@/components/LineDrawing.vue";
import PointerShape from "@/components/PointerShape.vue";
import { useDemo } from "@/composables/useDemo";
import { useSite } from "@/composables/useSite";
import { INK, SUN, VIOLET, WHITE } from "@/utils/colors";
import { GOODS, PASSWORD_INDEX } from "@/utils/line/demos";
import { drawLine } from "@/utils/line/drawing";
import { LineMorph } from "@/utils/line/lineMorph";
import { Spring } from "@/utils/spring";

const NARROW_WIDTH = 700;

const { text } = useSite();

const drawingRef = useTemplateRef("drawingRef");

const goodsIndex = ref(0);
const isNarrow = ref(false);
const morph = new LineMorph(GOODS[0]);
/** -1 sur l'ordinateur de gauche, 1 sur celui de droite */
const side = new Spring(-1, 60, 12);
const offset = shallowRef(-270);
const line = shallowRef(drawLine(morph.points));
let resizeObserver: ResizeObserver | undefined;

const reach = computed(() => (isNarrow.value ? 165 : 270));
const viewBox = computed(() => (isNarrow.value ? "-330 -160 660 330" : "-540 -160 1080 330"));

/** Un mot de passe avance jusqu'au bord, hésite, puis revient. */
function sideOf(phase: number, isReduced: boolean) {
  if (goodsIndex.value === PASSWORD_INDEX) {
    const isTrying = phase > 1 && phase < 2.7 && !isReduced;
    const shake = phase > 1.5 ? Math.sin(phase * 26) * 0.05 : 0;
    return isTrying ? shake - 0.5 : -1;
  }
  return phase > 0.9 && phase < 4.35 ? 1 : -1;
}

function show(index: number) {
  goodsIndex.value = index;
  morph.moveTo(GOODS[index]);
}

const { isPlaying, elapsed, restart } = useDemo(drawingRef, {
  duration: 4.6,
  still: 2.6,
  draw({ phase, seconds, isReduced }) {
    side.target = sideOf(phase, isReduced);
    const shift = side.step(seconds, isReduced) * reach.value;
    offset.value = shift;
    morph.step(seconds, isReduced);
    line.value = drawLine(morph.points, ([x, y, pressure]) => [x + shift, y, pressure]);
  },
  finish: () => show((goodsIndex.value + 1) % GOODS.length),
});

function pick(index: number) {
  show(index);
  restart();
}

onMounted(() => {
  if (drawingRef.value) {
    resizeObserver = new ResizeObserver(([{ contentRect }]) => {
      isNarrow.value = contentRect.width < NARROW_WIDTH;
    });
    resizeObserver.observe(drawingRef.value);
  }
});

onBeforeUnmount(() => resizeObserver?.disconnect());
</script>

<template>
  <feature-section id="clipboard" thread-side="right">
    <div class="clipboard-section-heading">
      <h2>{{ text.clipboard.title }}</h2>
      <p>{{ text.clipboard.text }}</p>
    </div>
    <div class="clipboard-section-panel">
      <svg
        ref="drawingRef"
        class="clipboard-section-drawing"
        :viewBox="viewBox"
        role="img"
        :aria-label="text.clipboard.drawing">
        <defs>
          <clipPath id="clipboard-destination">
            <rect x="0" y="-400" width="3000" height="900" />
          </clipPath>
        </defs>
        <g clip-path="url(#clipboard-destination)">
          <g :transform="`translate(${offset.toFixed(1)} 0)`">
            <path
              v-if="goodsIndex === 0"
              d="M-70 -94Q-70 -110 -54 -110H36L78 -68V110H-70Z"
              :fill="WHITE" />
            <g v-else-if="goodsIndex === 1">
              <rect x="-130" y="-94" width="260" height="204" rx="20" :fill="VIOLET" />
              <path d="M-130 72L-52 -14L6 52L46 14L130 84V110H-130Z" :fill="WHITE" />
              <circle cx="54" cy="-40" r="19" :fill="SUN" />
            </g>
            <path
              v-else-if="goodsIndex === 2"
              d="M-124 -74Q-124 -90 -108 -90H-46L-20 -60H108Q124 -60 124 -44V110H-124Z"
              :fill="SUN" />
          </g>
        </g>
        <line-drawing :line="line" :color="INK" />
        <pointer-shape :x="line.end[0]" :y="line.end[1]" />
      </svg>
    </div>
    <div class="clipboard-section-controls">
      <action-button
        v-for="(label, index) in text.clipboard.goods"
        :key="label"
        size="small"
        :tone="index === goodsIndex ? 'violet' : 'paper'"
        :aria-pressed="index === goodsIndex"
        @click="pick(index)">
        {{ label }}
      </action-button>
      <autoplay-toggle v-model="isPlaying" class="clipboard-section-toggle" :elapsed="elapsed" />
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.clipboard-section-heading {
  @include mixins.columns;

  align-items: end;
}

.clipboard-section-panel {
  @include mixins.panel;

  margin-top: 34px;
  padding-inline: 0;
  background: linear-gradient(90deg, variables.$lavender 50%, #ff9f86 50%);
}

.clipboard-section-drawing {
  @include mixins.drawing;
}

.clipboard-section-controls {
  @include mixins.controls;
}

.clipboard-section-toggle {
  color: variables.$violet;
}
</style>
