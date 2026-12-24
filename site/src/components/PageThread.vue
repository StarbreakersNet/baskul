<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef } from "vue";
import PointerShape from "@/components/PointerShape.vue";
import { useAnimation } from "@/composables/useAnimation";
import { useReducedMotion } from "@/composables/useReducedMotion";
import { provideThread } from "@/composables/useThread";
import { clamp } from "@/utils/math";
import { Spring } from "@/utils/spring";
import { threadPath, type ThreadMark } from "@/utils/thread";

/** En dessous, les marges sont trop étroites pour la ligne : même seuil que $medium */
const MIN_WIDTH = 1000;
const TABLE_STEP = 20;
const HIDDEN_LENGTH = 70;
const END_MARGIN = 34;

const stops = provideThread();
const isReduced = useReducedMotion();

const pageRef = useTemplateRef("pageRef");
const pathRef = useTemplateRef("pathRef");

const path = ref("");
const total = ref(0);
const drawn = ref(0);
const tip = shallowRef<[x: number, y: number]>([0, 0]);
/** La hauteur atteinte, tous les TABLE_STEP pixels de ligne */
let heights: number[] = [];
const run = new Spring(0, 20, 9);
let resizeObserver: ResizeObserver | undefined;

function markOf(section: HTMLElement, isLeft: boolean, page: DOMRect): ThreadMark {
  const { top, height } = section.getBoundingClientRect();
  const gutter = Math.max(page.width * 0.05, 20) * 0.42;
  return {
    x: isLeft ? gutter : page.width - gutter,
    top: top - page.top,
    middle: top - page.top + height / 2,
  };
}

function marksOf(page: DOMRect) {
  return [...stops]
    .map(({ section, side }) => markOf(section, side === "left", page))
    .sort((a, b) => a.top - b.top);
}

async function measure() {
  const page = pageRef.value?.getBoundingClientRect();
  const marks = page && page.width > MIN_WIDTH ? marksOf(page) : [];
  if (page && marks.length) {
    path.value = threadPath(marks, page.width / 2, page.height + END_MARGIN);
    await nextTick();
    total.value = pathRef.value?.getTotalLength() ?? 0;
    heights = Array.from(
      { length: Math.ceil(total.value / TABLE_STEP) },
      (_, index) => pathRef.value!.getPointAtLength(index * TABLE_STEP).y
    );
  } else {
    total.value = 0;
  }
}

function targetLength(page: HTMLElement) {
  const { top, bottom } = page.getBoundingClientRect();
  if (bottom < innerHeight * 0.9) {
    return total.value;
  }
  const eye = innerHeight * 0.55 - top;
  const index = heights.findIndex(height => height > eye);
  return index < 0 ? total.value : Math.max(0, index - 1) * TABLE_STEP;
}

useAnimation(pageRef, seconds => {
  if (total.value && pageRef.value && pathRef.value) {
    run.target = targetLength(pageRef.value);
    drawn.value = clamp(run.step(seconds, isReduced.value), 0, total.value);
    const { x, y } = pathRef.value.getPointAtLength(drawn.value);
    tip.value = [x, y];
  }
});

onMounted(() => {
  if (pageRef.value) {
    resizeObserver = new ResizeObserver(measure);
    resizeObserver.observe(pageRef.value);
  }
});

onBeforeUnmount(() => resizeObserver?.disconnect());
</script>

<template>
  <div ref="pageRef" class="page-thread">
    <slot />
    <svg v-show="total && drawn > HIDDEN_LENGTH" class="page-thread-drawing" aria-hidden="true">
      <path
        ref="pathRef"
        class="page-thread-line"
        :d="path"
        :stroke-dasharray="total"
        :stroke-dashoffset="total - drawn" />
      <pointer-shape :x="tip[0]" :y="tip[1]" :size="1.3" />
    </svg>
  </div>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.page-thread {
  position: relative;
}

.page-thread-drawing {
  position: absolute;
  inset: 0;
  z-index: 1;
  width: 100%;
  height: 100%;
  overflow: visible;
  pointer-events: none;
}

.page-thread-line {
  fill: none;
  stroke: variables.$coral;
  stroke-width: 9;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
