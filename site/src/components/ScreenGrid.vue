<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef } from "vue";
import AutoplayToggle from "@/components/AutoplayToggle.vue";
import PointerShape from "@/components/PointerShape.vue";
import { useDemo } from "@/composables/useDemo";
import { useSite } from "@/composables/useSite";
import { CORAL, INK, LAVENDER, LILAC, SUN, VIOLET, WHITE } from "@/utils/colors";
import { clamp, ease, mix } from "@/utils/math";
import {
  areNeighbors,
  bridgesOf,
  CELL_HEIGHT,
  CELL_WIDTH,
  cellAt,
  cellsOf,
  centerOf,
  moveScreen,
  NARROW_CELLS,
  NARROW_GRID,
  WIDE_CELLS,
  WIDE_GRID,
  type Cell,
} from "@/utils/screenGrid";
import { Spring } from "@/utils/spring";

type Position = [x: number, y: number];

interface HeldScreen {
  index: number;
  start: Position;
  offset: Position;
  hasMoved: boolean;
}

const NARROW_WIDTH = 700;
const DRAG_DISTANCE = 8;
const TRAIL_LENGTH = 34;
/** Au-dessus, le curseur passerait sur le texte de la section */
const MIN_FLIGHT_Y = 30;
const SCREENS = [
  { width: 172, height: 112, color: VIOLET },
  { width: 172, height: 112, color: SUN },
  { width: 136, height: 92, color: CORAL },
  { width: 172, height: 112, color: LILAC },
];
const ARROWS: Record<string, Cell> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

const { text } = useSite();

const gridRef = useTemplateRef("gridRef");

const size = ref(WIDE_GRID);
const cells = ref(WIDE_CELLS);
const held = shallowRef<HeldScreen | null>(null);
let resizeObserver: ResizeObserver | undefined;

const bridges = computed(() =>
  bridgesOf(cells.value, held.value?.hasMoved ? held.value.index : -1)
);
/** L'écran tenu passe au-dessus des autres */
const drawingOrder = computed(() =>
  SCREENS.map((_, index) => index).sort(
    (a, b) => Number(a === held.value?.index) - Number(b === held.value?.index)
  )
);

const positions = WIDE_CELLS.map(centerOf);
const lights = SCREENS.map((_, index) => new Spring(index ? 0 : 1, 40, 10));
const bounces = SCREENS.map(() => new Spring(1, 160, 11));

/** L'écran où va le curseur, et celui qui l'a encore */
let destination = 0;
let active = 0;
let travel = 1;
let isJump = false;
let departure: Position = positions[0];
const pointerX = new Spring(positions[0][0], 180, 26);
const pointerY = new Spring(positions[0][1], 180, 26);
let trail: Position[] = [];

const view = shallowRef(viewOf());

function viewOf() {
  return {
    screens: SCREENS.map((_, index) => ({
      x: positions[index][0],
      y: positions[index][1],
      light: clamp(lights[index].value),
      scale: bounces[index].value,
    })),
    pointer: [pointerX.value, pointerY.value],
    trail: trail.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(" "),
    isShortcutShown: isJump && travel > 0.05 && travel < 0.95,
  };
}

function visit(index: number) {
  if (index !== destination) {
    isJump = !areNeighbors(cells.value[destination], cells.value[index]);
    departure = [pointerX.value, pointerY.value];
    destination = index;
    travel = 0;
  }
}

function moveScreens(seconds: number, isReduced: boolean) {
  const amount = isReduced ? 1 : 1 - Math.exp(-seconds * 10);
  for (const [index, position] of positions.entries()) {
    if (held.value?.index !== index || !held.value.hasMoved) {
      const [x, y] = centerOf(cells.value[index]);
      position[0] = mix(position[0], x, amount);
      position[1] = mix(position[1], y, amount);
    }
    lights[index].target = index === active ? 1 : 0;
    lights[index].step(seconds, isReduced);
    bounces[index].step(seconds, isReduced);
  }
}

function movePointer(seconds: number, isReduced: boolean) {
  travel = isReduced ? 1 : Math.min(1, travel + seconds / (isJump ? 1.25 : 0.85));
  const amount = ease(travel);
  const height = Math.sin(Math.PI * amount) * (isJump ? 150 : 26);
  pointerX.target = mix(departure[0], positions[destination][0], amount);
  const flight = mix(departure[1], positions[destination][1] - 6, amount) - height;
  pointerY.target = Math.max(MIN_FLIGHT_Y, flight);
  pointerX.step(seconds, isReduced);
  pointerY.step(seconds, isReduced);
  trail = isReduced ? [] : [...trail, [pointerX.value, pointerY.value] as Position];
  trail = trail.slice(-TRAIL_LENGTH);
  if (travel > 0.8 && active !== destination) {
    active = destination;
    bounces[active].speed = 2.4;
  }
}

const { isPlaying, elapsed, restart } = useDemo(gridRef, {
  duration: 2.7,
  still: 0,
  draw({ seconds, isReduced }) {
    moveScreens(seconds, isReduced);
    movePointer(seconds, isReduced);
    view.value = viewOf();
  },
  finish() {
    if (!held.value) {
      visit((destination + 1) % SCREENS.length);
    }
  },
});

function positionIn(event: PointerEvent): Position {
  const matrix = gridRef.value!.getScreenCTM()!.inverse();
  const { x, y } = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix);
  return [x, y];
}

function grab(event: PointerEvent, index: number) {
  const [x, y] = positionIn(event);
  held.value = {
    index,
    start: [x, y],
    offset: [positions[index][0] - x, positions[index][1] - y],
    hasMoved: false,
  };
  gridRef.value!.setPointerCapture(event.pointerId);
}

function drag(event: PointerEvent) {
  if (held.value) {
    const { index, start, offset, hasMoved } = held.value;
    const [x, y] = positionIn(event);
    if (!hasMoved && Math.hypot(x - start[0], y - start[1]) > DRAG_DISTANCE) {
      held.value = { ...held.value, hasMoved: true };
    }
    if (held.value.hasMoved) {
      positions[index] = [x + offset[0], y + offset[1]];
    }
  }
}

function drop() {
  if (held.value) {
    const { index, hasMoved } = held.value;
    if (hasMoved) {
      const [x, y] = positions[index];
      cells.value = moveScreen(cells.value, index, cellAt(x, y, size.value));
      bounces[index].speed = 2.4;
    } else {
      visit(index);
    }
    held.value = null;
    restart();
  }
}

function moveWithArrow(index: number, [columns, rows]: Cell) {
  const [column, row] = cells.value[index];
  const target: Cell = [
    clamp(column + columns, 0, size.value.columns - 1),
    clamp(row + rows, 0, size.value.rows - 1),
  ];
  cells.value = moveScreen(cells.value, index, target);
}

function handleKeyDown(event: KeyboardEvent, index: number) {
  const isArrow = event.key in ARROWS;
  const isAction = event.key === "Enter" || event.key === " ";
  if (isArrow) {
    moveWithArrow(index, ARROWS[event.key]);
  } else if (isAction) {
    visit(index);
  }
  if (isArrow || isAction) {
    event.preventDefault();
    restart();
  }
}

/** Passe de 5 cases de large à 3, quand la place manque. */
function fitGrid(width: number) {
  const nextSize = width < NARROW_WIDTH ? NARROW_GRID : WIDE_GRID;
  if (nextSize !== size.value) {
    size.value = nextSize;
    cells.value = nextSize === NARROW_GRID ? NARROW_CELLS : WIDE_CELLS;
  }
}

onMounted(() => {
  if (gridRef.value) {
    resizeObserver = new ResizeObserver(([{ contentRect }]) => fitGrid(contentRect.width));
    resizeObserver.observe(gridRef.value);
  }
});

onBeforeUnmount(() => resizeObserver?.disconnect());
</script>

<template>
  <div>
    <svg
      ref="gridRef"
      class="screen-grid-drawing"
      :viewBox="`0 0 ${size.columns * CELL_WIDTH} ${size.rows * CELL_HEIGHT}`"
      role="group"
      :aria-label="text.placement.drawing"
      @pointermove="drag($event)"
      @pointerup="drop()"
      @pointercancel="drop()">
      <rect
        v-for="[column, row] in cellsOf(size)"
        :key="`${column}-${row}`"
        :x="column * CELL_WIDTH + 8"
        :y="row * CELL_HEIGHT + 8"
        :width="CELL_WIDTH - 16"
        :height="CELL_HEIGHT - 16"
        rx="24"
        :fill="WHITE"
        fill-opacity="0.4"
        :stroke="LAVENDER"
        stroke-width="3"
        stroke-dasharray="3 10"
        stroke-linecap="round" />
      <rect
        v-for="bridge in bridges"
        :key="`${bridge.x}-${bridge.y}`"
        :x="bridge.x - (bridge.isVertical ? 12 : 48)"
        :y="bridge.y - (bridge.isVertical ? 48 : 12)"
        :width="bridge.isVertical ? 24 : 96"
        :height="bridge.isVertical ? 96 : 24"
        rx="12"
        :fill="CORAL" />
      <g
        v-for="index in drawingOrder"
        :key="index"
        class="screen-grid-screen"
        :class="{ 'screen-grid-screen--held': held?.index === index }"
        :transform="`translate(${view.screens[index].x.toFixed(1)} ${view.screens[index].y.toFixed(1)})`"
        role="button"
        tabindex="0"
        :aria-label="text.placement.screens[index]"
        @pointerdown="grab($event, index)"
        @keydown="handleKeyDown($event, index)">
        <g
          :transform="`scale(${view.screens[index].scale.toFixed(3)}) translate(${-SCREENS[index].width / 2} ${-SCREENS[index].height / 2})`">
          <rect
            x="6"
            y="6"
            :width="SCREENS[index].width"
            :height="SCREENS[index].height"
            rx="16"
            :fill="WHITE" />
          <rect
            x="6"
            y="6"
            :width="SCREENS[index].width"
            :height="SCREENS[index].height"
            rx="16"
            :fill="SCREENS[index].color"
            :opacity="view.screens[index].light.toFixed(3)" />
          <rect
            :width="SCREENS[index].width"
            :height="SCREENS[index].height"
            rx="16"
            fill="none"
            :stroke="INK"
            stroke-width="6" />
        </g>
        <text class="screen-grid-name" y="102" :fill="INK">
          {{ text.placement.screens[index] }}
        </text>
      </g>
      <g class="screen-grid-cursor">
        <polyline
          :points="view.trail"
          fill="none"
          :stroke="CORAL"
          stroke-width="9"
          stroke-linecap="round"
          stroke-linejoin="round" />
        <g
          class="screen-grid-shortcut"
          :class="{ 'screen-grid-shortcut--shown': view.isShortcutShown }"
          :transform="`translate(${(view.pointer[0] + 96).toFixed(1)} ${(view.pointer[1] - 24).toFixed(1)})`">
          <rect x="-62" y="-20" width="124" height="38" rx="12" :fill="INK" />
          <text class="screen-grid-shortcut-text" y="7" :fill="WHITE">
            {{ text.placement.shortcut }}
          </text>
        </g>
        <pointer-shape :x="view.pointer[0]" :y="view.pointer[1]" :size="2.2" />
      </g>
    </svg>
    <div class="screen-grid-controls">
      <autoplay-toggle v-model="isPlaying" class="screen-grid-toggle" :elapsed="elapsed" />
      <p>{{ text.placement.hint }}</p>
    </div>
  </div>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.screen-grid-drawing {
  @include mixins.drawing;
}

.screen-grid-screen {
  cursor: grab;
  touch-action: none;
}

.screen-grid-screen--held {
  cursor: grabbing;
}

.screen-grid-name {
  font-size: 23px;
  text-anchor: middle;
  user-select: none;
}

.screen-grid-cursor {
  pointer-events: none;
}

.screen-grid-shortcut {
  opacity: 0;
  transition: opacity 0.15s;
}

.screen-grid-shortcut--shown {
  opacity: 1;
}

.screen-grid-shortcut-text {
  font-size: 19px;
  text-anchor: middle;
}

.screen-grid-controls {
  @include mixins.controls;

  flex-wrap: nowrap;
}

.screen-grid-toggle {
  color: variables.$violet;
}
</style>
