<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { IconPlus } from "@tabler/icons-vue";
import HAlert from "@/components/c/hAlert.vue";
import HButton from "@/components/c/hButton.vue";
import HFlex from "@/components/c/hFlex.vue";
import HIcon from "@/components/c/hIcon.vue";
import HText from "@/components/c/hText.vue";
import HotkeyInput from "@/components/HotkeyInput.vue";
import SettingRow from "@/components/SettingRow.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import SceneScreen from "@/components/scene/SceneScreen.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import { useSceneColors } from "@/composables/useSceneColors";
import { deskEdges } from "@/utils/desk";
import {
  gridCells,
  gridColumns,
  isolatedMachines,
  nextSeat,
  type GridCell,
} from "@/utils/layoutGrid";
import { osIcon, osLabel } from "@/utils/os";
import type { Edge, LayoutMachine } from "@/types/Config";
import type { Peer } from "@/types/Daemon";
import type { DeskMachine } from "@/types/Scene";

interface Drag {
  name: string;
  x: number;
  y: number;
  startX: number;
  startY: number;
  hasMoved: boolean;
}

const machines = defineModel<LayoutMachine[]>({ required: true });

const { primaryName, os, peers, newSide, cornerSize, hasEdges } = defineProps<{
  primaryName: string;
  os: string;
  peers: Peer[];
  /** Côté où se place une nouvelle pilotée */
  newSide: Edge;
  /** Coins neutres, en pixels d'écran */
  cornerSize: number;
  hasEdges: boolean;
}>();

// Au-delà, le geste est un glisser et non un clic
const DRAG_THRESHOLD_PX = 4;
const CORNER_SCALE = 0.9;
const MAX_CORNER_PX = 28;

const { t } = useI18n();

const selectedName = ref<string | null>(null);
const drag = ref<Drag | null>(null);
const hoveredCell = ref<string | null>(null);

const colors = useSceneColors();

const unplacedPeers = computed(() =>
  peers.filter(peer => !machines.value.some(machine => machine.name === peer.name))
);
const cells = computed(() => gridCells(machines.value));
const columnsStyle = computed(() => ({
  "--columns": gridColumns(machines.value),
}));
const seat = computed(() => nextSeat(machines.value, newSide));
const cornerPx = computed(() =>
  hasEdges ? `${Math.min(MAX_CORNER_PX, cornerSize * CORNER_SCALE)}px` : "0px"
);
// La grille a une rangée libre autour des machines
const edges = computed(() =>
  deskEdges([primaryTile(), ...machines.value.map(machineTile)]).map(edge => ({
    ...edge,
    style: { "--x": edge.x + 1, "--y": edge.y + 1 },
  }))
);
const isolated = computed(() => isolatedMachines(machines.value));
const selectedMachine = computed(() =>
  machines.value.find(machine => machine.name === selectedName.value)
);
const selectedHelp = computed(() => {
  const peer = selectedMachine.value && peerOf(selectedMachine.value.name);
  return peer ? osLabel(peer.os) : t("settings.layout.offlineHelp");
});
const hotkey = computed({
  get: () => selectedMachine.value?.hotkey ?? "",
  set: (value: string) => {
    machines.value = machines.value.map(machine =>
      machine.name === selectedName.value ? withHotkey(machine, value) : machine
    );
  },
});

function peerOf(name: string) {
  return peers.find(peer => peer.name === name);
}

function primaryTile(): DeskMachine {
  return { key: "0,0", name: primaryName, detail: "", x: 0, y: 0, isOnline: true, target: null };
}

function machineTile(machine: LayoutMachine): DeskMachine {
  const { name, x, y } = machine;
  return { key: name, name, detail: "", x, y, isOnline: !!peerOf(name), target: null };
}

function withHotkey(machine: LayoutMachine, value: string): LayoutMachine {
  const { name, x, y } = machine;
  return value ? { name, x, y, hotkey: value } : { name, x, y };
}

/** Une pilotée déjà en (x, y) prend la place de celle qu'on déplace */
function swapInto(moving: LayoutMachine, x: number, y: number) {
  return machines.value.map(machine => {
    if (machine.name === moving.name) {
      return { ...machine, x, y };
    }
    return machine.x === x && machine.y === y ? { ...machine, x: moving.x, y: moving.y } : machine;
  });
}

function place(name: string, x: number, y: number) {
  const moving = machines.value.find(machine => machine.name === name);
  const isOccupied = machines.value.some(machine => machine.x === x && machine.y === y);
  const isPrimaryCell = x === 0 && y === 0;
  if (!isPrimaryCell && (moving || !isOccupied)) {
    machines.value = moving ? swapInto(moving, x, y) : [...machines.value, { name, x, y }];
    selectedName.value = name;
  }
}

function remove(name: string) {
  machines.value = machines.value.filter(machine => machine.name !== name);
  selectedName.value = null;
}

function toggleSelection(name: string) {
  selectedName.value = selectedName.value === name ? null : name;
}

function cellAt(x: number, y: number) {
  const element = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-cell]");
  return element?.dataset.cell ?? null;
}

function handlePointerDown(event: PointerEvent, name: string) {
  if (event.button === 0) {
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    const { clientX: x, clientY: y } = event;
    drag.value = { name, x, y, startX: x, startY: y, hasMoved: false };
  }
}

function handlePointerMove(event: PointerEvent) {
  const current = drag.value;
  if (current) {
    current.x = event.clientX;
    current.y = event.clientY;
    current.hasMoved ||=
      Math.hypot(current.x - current.startX, current.y - current.startY) > DRAG_THRESHOLD_PX;
    hoveredCell.value = current.hasMoved ? cellAt(current.x, current.y) : null;
  }
}

function handlePointerUp() {
  const current = drag.value;
  const target = hoveredCell.value;
  drag.value = null;
  hoveredCell.value = null;
  if (current && !current.hasMoved) {
    toggleSelection(current.name);
  } else if (current && target) {
    const [x, y] = target.split(",").map(Number);
    place(current.name, x, y);
  }
}

function handleCellClick(cell: GridCell) {
  if (selectedName.value && !cell.isPrimary && !cell.machine) {
    place(selectedName.value, cell.x, cell.y);
  }
}

function cellClasses(cell: GridCell) {
  const isFree = !cell.machine && !cell.isPrimary;
  return {
    "layout-cell--empty": isFree,
    "layout-cell--target": hoveredCell.value === cell.key && !cell.isPrimary,
    "layout-cell--pick": !!selectedName.value && isFree,
  };
}

function tileClasses(name: string) {
  return {
    "layout-tile--on": selectedName.value === name,
    "layout-tile--dragging": drag.value?.hasMoved && drag.value.name === name,
  };
}
</script>

<template>
  <div>
    <scene-stage class="layout-stage">
      <div class="layout-grid" role="grid" :style="columnsStyle">
        <div
          v-for="cell in cells"
          :key="cell.key"
          :class="['layout-cell', cellClasses(cell)]"
          :data-cell="cell.key"
          @click="handleCellClick(cell)">
          <transition mode="out-in" name="fade">
            <scene-screen v-if="cell.isPrimary" class="layout-screen" is-lit>
              <span class="layout-label">
                <span class="layout-name">{{ primaryName }}</span>
                <span class="layout-sub">{{ $t("settings.layout.primary") }}</span>
              </span>
              <span v-for="corner in 4" :key="corner" class="layout-corner" />
            </scene-screen>
            <div
              v-else-if="cell.machine"
              :aria-pressed="selectedName === cell.machine.name"
              :class="['layout-tile', tileClasses(cell.machine.name)]"
              role="button"
              tabindex="0"
              @keydown.enter.prevent="toggleSelection(cell.machine.name)"
              @pointercancel="drag = null"
              @pointerdown="handlePointerDown($event, cell.machine.name)"
              @pointermove="handlePointerMove($event)"
              @pointerup="handlePointerUp()">
              <scene-screen class="layout-screen" :is-offline="!peerOf(cell.machine.name)">
                <span class="layout-label">
                  <span class="layout-name">{{ cell.machine.name }}</span>
                  <span class="layout-sub">
                    {{
                      peerOf(cell.machine.name)
                        ? $t("settings.layout.connected")
                        : $t("settings.layout.offline")
                    }}
                  </span>
                </span>
              </scene-screen>
            </div>
            <span v-else-if="cell.key === seat" class="layout-seat">
              <h-icon :component="IconPlus" :size="15" />
              {{ $t("settings.layout.newSeat") }}
            </span>
          </transition>
        </div>
        <span
          v-for="edge in edges"
          :key="edge.key"
          :class="[
            'layout-edge',
            {
              'layout-edge--vertical': edge.isVertical,
              'layout-edge--open': hasEdges && edge.isOpen,
            },
          ]"
          :style="edge.style" />
      </div>
    </scene-stage>

    <expand-transition>
      <div v-if="unplacedPeers.length" class="layout-block">
        <h-flex align="center" :size="8">
          <h-text class="small-text" depth="3">{{ $t("settings.layout.unplaced") }}</h-text>
          <div
            v-for="peer in unplacedPeers"
            :key="peer.name"
            :class="['layout-chip', tileClasses(peer.name)]"
            role="button"
            tabindex="0"
            @pointercancel="drag = null"
            @pointerdown="handlePointerDown($event, peer.name)"
            @pointermove="handlePointerMove($event)"
            @pointerup="handlePointerUp()">
            <h-icon :size="16"><component :is="osIcon(peer.os)" /></h-icon>
            <span class="layout-name">{{ peer.name }}</span>
          </div>
        </h-flex>
      </div>
    </expand-transition>

    <expand-transition>
      <div v-if="isolated.length" class="layout-block">
        <h-alert type="warning">
          {{ $t("settings.layout.isolated", { names: isolated.join(", ") }, isolated.length) }}
        </h-alert>
      </div>
    </expand-transition>

    <h-text class="layout-hint" depth="3" tag="div">
      {{ selectedName ? $t("settings.layout.pickHint") : $t("settings.layout.dragHint") }}
    </h-text>

    <expand-transition>
      <div v-if="selectedMachine" class="layout-details">
        <setting-row :help="selectedHelp" :label="selectedMachine.name">
          <h-button size="small" @click="remove(selectedMachine.name)">
            {{ $t("settings.layout.remove") }}
          </h-button>
        </setting-row>
        <setting-row :help="$t('settings.layout.hotkeyHelp')" :label="$t('settings.layout.hotkey')">
          <hotkey-input v-model="hotkey" :os="os" />
        </setting-row>
      </div>
    </expand-transition>

    <transition name="fade">
      <div
        v-if="drag?.hasMoved"
        class="layout-ghost"
        :style="{ left: `${drag.x}px`, top: `${drag.y}px` }">
        <span class="layout-name">{{ drag.name }}</span>
      </div>
    </transition>
  </div>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.layout-stage {
  padding: 14px;
  container-type: inline-size;
}

// Une case : la plus grande qui tienne dans la largeur, au format 16:10
.layout-grid {
  --width: min(calc(100cqw / var(--columns)), 156px);
  --height: calc(var(--width) / 1.6);

  position: relative;
  display: grid;
  grid-template-columns: repeat(var(--columns), var(--width));
  grid-auto-rows: var(--height);
  justify-content: start;
  width: calc(var(--width) * var(--columns));
  margin: 0 auto;
  user-select: none;
}

.layout-cell {
  position: relative;
  padding: 4px;
}

.layout-cell--empty::before {
  content: "";
  position: absolute;
  inset: 4px;
  border: 1.5px dashed v-bind("colors.line");
  border-radius: 12px;
  opacity: 0.45;
  transition:
    opacity 0.2s ease,
    background 0.2s ease;
}

.layout-cell--pick {
  cursor: pointer;

  &::before {
    opacity: 1;
  }
}

.layout-cell--target::before {
  border-color: v-bind("colors.accent");
  border-style: solid;
  background: v-bind("colors.tint");
  opacity: 1;
}

.layout-screen {
  width: 100%;
  height: 100%;
}

.layout-tile {
  height: 100%;
  border-radius: 12px;
  outline: 2px solid transparent;
  outline-offset: 2px;
  cursor: grab;
  touch-action: none;
  transition: outline-color 0.2s ease;

  &:focus-visible {
    outline-color: v-bind("colors.line");
  }
}

.layout-tile--on,
.layout-tile--on:focus-visible {
  outline-color: v-bind("colors.accent");
}

.layout-tile--dragging {
  opacity: 0.35;
}

.layout-label {
  display: flex;
  flex-direction: column;
  gap: 1px;
  padding: 10px 12px;
}

.layout-name {
  overflow: hidden;
  font-size: 14px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.layout-sub {
  overflow: hidden;
  font-size: 12px;
  opacity: 0.75;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.layout-seat {
  position: absolute;
  inset: 4px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  align-items: center;
  justify-content: center;
  color: v-bind("colors.muted");
  font-size: 12px;
  text-align: center;
}

// Coin neutre : le bord n'y fait pas changer de machine
.layout-corner {
  position: absolute;
  width: v-bind(cornerPx);
  height: v-bind(cornerPx);
  background: rgba(255, 255, 255, 0.38);
  transition:
    width 0.25s ease,
    height 0.25s ease;

  &:nth-of-type(2) {
    top: 0;
    left: 0;
    border-bottom-right-radius: 100%;
  }

  &:nth-of-type(3) {
    top: 0;
    right: 0;
    border-bottom-left-radius: 100%;
  }

  &:nth-of-type(4) {
    bottom: 0;
    left: 0;
    border-top-right-radius: 100%;
  }

  &:nth-of-type(5) {
    right: 0;
    bottom: 0;
    border-top-left-radius: 100%;
  }
}

.layout-edge {
  position: absolute;
  top: calc(var(--y) * var(--height) - 1.5px);
  left: calc(var(--x) * var(--width) - var(--width) * 0.22);
  width: calc(var(--width) * 0.44);
  height: 3px;
  border-radius: 2px;
  background: v-bind("colors.accent");
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.3s ease;
}

.layout-edge--vertical {
  top: calc(var(--y) * var(--height) - var(--height) * 0.22);
  left: calc(var(--x) * var(--width) - 1.5px);
  width: 3px;
  height: calc(var(--height) * 0.44);
}

.layout-edge--open {
  opacity: 1;
}

.layout-chip {
  display: flex;
  gap: 6px;
  align-items: center;
  padding: 4px 12px;
  border-radius: 999px;
  background: v-bind("colors.tint");
  outline: 2px solid transparent;
  cursor: grab;
  touch-action: none;
}

.layout-ghost {
  position: fixed;
  z-index: 10;
  max-width: 180px;
  padding: 9px 16px;
  border-radius: 12px;
  background: v-bind("colors.lit");
  box-shadow: 0 8px 22px rgba(20, 12, 70, 0.35);
  color: v-bind("colors.onLit");
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.layout-block {
  padding-top: 10px;
}

.layout-hint {
  margin-top: 8px;
  font-size: variables.$font-size-help;
}

.layout-details {
  padding-top: 6px;
}

@container (max-width: 460px) {
  .layout-label {
    padding: 6px 7px;
  }

  .layout-name {
    font-size: 11.5px;
  }

  .layout-sub,
  .layout-seat {
    font-size: 10px;
  }
}
</style>
