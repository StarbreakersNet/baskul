<script setup lang="ts">
import { computed } from "vue";
import HIcon from "@/components/c/hIcon.vue";
import SceneScreen from "@/components/scene/SceneScreen.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import { useSceneColors } from "@/composables/useSceneColors";
import { KEYBOARD_ROWS, type DrawnKey } from "@/utils/keyboardRows";

const {
  highlight,
  target = "",
  isSwapped = false,
} = defineProps<{
  /** Touches mises en avant */
  highlight: "media" | "iso";
  /** Machine où agissent les touches multimédia */
  target?: string;
  /** Touches ² et < échangées */
  isSwapped?: boolean;
}>();

const colors = useSceneColors();

const rows = computed(() =>
  KEYBOARD_ROWS.map(row => row.map(key => ({ ...key, label: labelOf(key) })))
);

function labelOf(key: DrawnKey) {
  const isSection = key.id === "section";
  const label = isSwapped === isSection ? "<" : "²";
  return highlight === "iso" && key.kind === "iso" ? label : "";
}
</script>

<template>
  <scene-stage class="keyboard-picture">
    <div class="keyboard-board">
      <div v-for="(row, index) in rows" :key="index" class="keyboard-row">
        <span
          v-for="key in row"
          :key="key.id"
          :class="['keyboard-key', { 'keyboard-key--on': key.kind === highlight }]"
          :style="{ flexGrow: key.width ?? 1 }">
          <h-icon v-if="key.icon && highlight === 'media'" :component="key.icon" :size="13" />
          <transition v-else mode="out-in" name="fade">
            <span :key="key.label">{{ key.label }}</span>
          </transition>
        </span>
      </div>
    </div>
    <template v-if="target">
      <span class="keyboard-arrow" />
      <scene-screen class="keyboard-target" is-lit>
        <transition mode="out-in" name="fade">
          <span :key="target" class="keyboard-target-name">{{ target }}</span>
        </transition>
        <span class="keyboard-volume">
          <span v-for="bar in 5" :key="bar" class="keyboard-bar" />
        </span>
      </scene-screen>
    </template>
  </scene-stage>
</template>

<style lang="scss" scoped>
.keyboard-picture {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 176px;
  padding: 16px 20px;
  box-sizing: border-box;
}

.keyboard-board {
  display: flex;
  flex: 0 1 400px;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  padding: 9px;
  border-radius: 13px;
  background: v-bind("colors.glass");
  box-shadow: inset 0 0 0 1.5px v-bind("colors.line");
}

.keyboard-row {
  display: flex;
  gap: 4px;
}

.keyboard-key {
  display: grid;
  flex: 1 1 0;
  height: 21px;
  min-width: 0;
  place-items: center;
  border-radius: 5px;
  background: v-bind("colors.tint");
  color: v-bind("colors.muted");
  font-size: 11px;
  font-weight: 600;
  transition:
    background 0.25s ease,
    color 0.25s ease;
}

.keyboard-key--on {
  background: v-bind("colors.lit");
  color: v-bind("colors.onLit");
}

.keyboard-arrow {
  position: relative;
  flex: 0 1 70px;
  min-width: 24px;
  height: 2px;
  margin: 0 8px;
  background: linear-gradient(90deg, transparent, v-bind("colors.accent"));
}

.keyboard-target {
  flex: none;
  width: 138px;
  height: 87px;
}

.keyboard-target-name {
  display: block;
  padding: 10px 12px;
  overflow: hidden;
  font-size: 13.5px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.keyboard-volume {
  position: absolute;
  bottom: 12px;
  left: 12px;
  display: flex;
  gap: 3px;
  align-items: flex-end;
}

.keyboard-bar {
  width: 5px;
  border-radius: 2px;
  background: v-bind("colors.onLit");

  @for $i from 1 through 5 {
    &:nth-child(#{$i}) {
      height: 4px + $i * 4px;
      opacity: if($i > 3, 0.35, 0.95);
    }
  }
}
</style>
