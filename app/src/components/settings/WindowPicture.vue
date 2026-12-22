<script setup lang="ts">
import { useThemeVars } from "naive-ui";
import { IconBattery3, IconWifi } from "@tabler/icons-vue";
import HIcon from "@/components/c/hIcon.vue";
import SceneCursor from "@/components/scene/SceneCursor.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import logo from "@/assets/logo.svg";
import { useSceneColors } from "@/composables/useSceneColors";
import type { BaskulConfig } from "@/types/Config";

const { ui, machine, peer } = defineProps<{
  ui: BaskulConfig["ui"];
  /** Nom de cette machine */
  machine: string;
  /** Nom d'une autre machine */
  peer: string;
}>();

const themeVars = useThemeVars();
const colors = useSceneColors();
</script>

<template>
  <scene-stage class="window-picture">
    <div class="window-desktop">
      <div class="window-bar">
        <span class="window-tray">
          <span :class="['window-tray-icon', `window-tray-icon--${ui.tray_icon}`]" />
          <h-icon :component="IconWifi" :size="15" />
          <h-icon :component="IconBattery3" :size="17" />
          <span class="window-clock">09:41</span>
        </span>
      </div>
      <transition name="window-toast">
        <div v-if="ui.notifications" class="window-toast">
          <img alt="" class="window-toast-logo" :src="logo" />
          <span>{{ $t("home.eventConnected", { name: peer }) }}</span>
        </div>
      </transition>
      <scene-cursor class="window-cursor" :size="26" />
      <transition name="fade">
        <span v-if="ui.arrival_bubble" class="window-bubble">{{ machine }}</span>
      </transition>
    </div>
  </scene-stage>
</template>

<style lang="scss" scoped>
.window-picture {
  height: 196px;
  padding: 16px 16px 0;
  box-sizing: border-box;
}

.window-desktop {
  position: relative;
  max-width: 560px;
  height: 100%;
  margin: 0 auto;
  overflow: hidden;
  border: 2px solid v-bind("colors.line");
  border-bottom: 0;
  border-radius: 14px 14px 0 0;
  background: v-bind("colors.glass");
}

.window-bar {
  display: flex;
  justify-content: flex-end;
  height: 28px;
  padding: 0 12px;
  background: v-bind("colors.tint");
  color: v-bind("colors.ink");
}

.window-tray {
  display: flex;
  gap: 9px;
  align-items: center;
}

.window-clock {
  font-size: 12px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.window-tray-icon {
  width: 18px;
  height: 18px;
  background: v-bind("colors.ink");
  mask: url("@/assets/logo.svg") center / contain no-repeat;
  transition: background-color 0.3s ease;
}

.window-tray-icon--color {
  background: v-bind("themeVars.successColor");
}

.window-toast {
  position: absolute;
  top: 40px;
  right: 12px;
  display: flex;
  gap: 10px;
  align-items: center;
  max-width: 260px;
  padding: 10px 14px;
  border-radius: 12px;
  background: v-bind("themeVars.popoverColor");
  box-shadow: v-bind("themeVars.boxShadow2");
  color: v-bind("colors.ink");
  font-size: 13px;
}

.window-toast-logo {
  width: 24px;
  height: 24px;
}

.window-cursor {
  position: absolute;
  top: 92px;
  left: 17%;
}

.window-bubble {
  position: absolute;
  top: 120px;
  left: calc(17% + 24px);
  padding: 5px 13px;
  border-radius: 999px;
  background: v-bind("colors.lit");
  color: v-bind("colors.onLit");
  font-size: 13px;
  font-weight: 600;
}

.window-toast-enter-active,
.window-toast-leave-active {
  transition:
    opacity 0.25s ease,
    transform 0.35s cubic-bezier(0.22, 0.9, 0.3, 1);
}

.window-toast-enter-from,
.window-toast-leave-to {
  opacity: 0;
  transform: translateX(30px);
}

@media (prefers-reduced-motion: reduce) {
  .window-toast-enter-active,
  .window-toast-leave-active {
    transition: none;
  }
}
</style>
