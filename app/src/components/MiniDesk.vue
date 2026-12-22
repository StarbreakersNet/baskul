<script setup lang="ts">
import { useThemeVars } from "naive-ui";
import DeskScene from "@/components/scene/DeskScene.vue";
import { useMachines } from "@/composables/useMachines";
import { useSceneColors } from "@/composables/useSceneColors";

const emit = defineEmits<{
  opened: [];
}>();

const themeVars = useThemeVars();
const colors = useSceneColors();
const { desk, active, activeKey, isConnected } = useMachines();
</script>

<template>
  <button
    :aria-label="$t('home.eventSwitchedTo', { name: active?.name ?? '' })"
    class="mini-desk"
    type="button"
    @click="emit('opened')">
    <desk-scene :active="activeKey" class="mini-desk-scene" is-compact :machines="desk" />
    <span class="mini-desk-text">
      <span class="mini-desk-overline">
        {{ isConnected ? $t("home.keyboardMouseOn") : $t("home.waiting") }}
      </span>
      <span class="mini-desk-name">{{ active?.name }}</span>
    </span>
  </button>
</template>

<style lang="scss" scoped>
.mini-desk {
  display: flex;
  flex-direction: column;
  width: 100%;
  padding: 0;
  overflow: hidden;
  border: 1px solid v-bind("themeVars.dividerColor");
  border-radius: 12px;
  background: none;
  color: v-bind("colors.ink");
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: border-color 0.2s ease;

  &:hover,
  &:focus-visible {
    border-color: v-bind("colors.accent");
    outline: none;
  }
}

.mini-desk-scene {
  width: 100%;
  height: 62px;
  border-radius: 0;
}

.mini-desk-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 7px 11px 9px;
}

.mini-desk-overline {
  color: v-bind("colors.muted");
  font-size: 11.5px;
}

.mini-desk-name {
  overflow: hidden;
  font-size: 13px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
