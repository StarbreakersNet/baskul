<script setup lang="ts">
import { useThemeVars } from "naive-ui";
import HText from "@/components/c/hText.vue";
import BrandMark from "@/components/BrandMark.vue";
import BrandName from "@/components/BrandName.vue";
import WindowControls from "@/components/WindowControls.vue";

const themeVars = useThemeVars();
</script>

<template>
  <div class="app-splash" data-tauri-drag-region="deep">
    <window-controls class="app-splash-controls app-splash-controls--left" side="left" />
    <window-controls class="app-splash-controls app-splash-controls--right" side="right" />
    <brand-mark is-moving :size="112" />
    <brand-name :height="26" />
    <h-text class="app-splash-text" depth="3">{{ $t("splash.connecting") }}</h-text>
  </div>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.app-splash {
  position: fixed;
  inset: 0;
  z-index: 100;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  background: v-bind("themeVars.bodyColor");
  color: v-bind("themeVars.textColor1");
}

.app-splash-controls {
  position: absolute;
}

// Aux mêmes places que dans la fenêtre : le menu à gauche, la barre du haut à droite
.app-splash-controls--left {
  top: 24px;
  left: 24px;
}

.app-splash-controls--right {
  top: variables.$panel-gap + 1px;
  right: variables.$panel-gap + 1px;
  height: variables.$bar-height - 2px;
}

.app-splash-text {
  margin-top: 8px;
}
</style>
