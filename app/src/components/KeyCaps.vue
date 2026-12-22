<script setup lang="ts">
import { useSceneColors } from "@/composables/useSceneColors";
import { hotkeyParts } from "@/utils/hotkey";

const { hotkey, isQuiet = false } = defineProps<{
  hotkey: string;
  /** Sur un bouton : prend la couleur du texte autour */
  isQuiet?: boolean;
}>();

const colors = useSceneColors();
</script>

<template>
  <span :class="['key-caps', { 'key-caps--quiet': isQuiet }]">
    <kbd v-for="part in hotkeyParts(hotkey)" :key="part" class="key-cap">{{ part }}</kbd>
  </span>
</template>

<style lang="scss" scoped>
.key-caps {
  display: inline-flex;
  gap: 4px;
}

.key-cap {
  min-width: 12px;
  padding: 2px 7px 3px;
  border-radius: 6px;
  background: v-bind("colors.tint");
  box-shadow: inset 0 -1.5px 0 v-bind("colors.line");
  color: v-bind("colors.ink");
  font: inherit;
  font-size: 12px;
  font-weight: 600;
  text-align: center;
  white-space: nowrap;
}

.key-caps--quiet .key-cap {
  padding-block: 1px 2px;
  background: color-mix(in srgb, currentColor 18%, transparent);
  box-shadow: none;
  color: inherit;
  font-size: 11px;
}
</style>
