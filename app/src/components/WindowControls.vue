<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useThemeVars } from "naive-ui";
import { PANEL_RADIUS } from "@/utils/naiveTheme";
import { hostOs } from "@/utils/os";

const CLOSE_RED = "#c42b1c";
const CORNER = `${parseInt(PANEL_RADIUS) - 1}px`;
const GLYPHS = {
  minimize: "M0.5 5.5H10.5",
  maximize: "M1 1H10V10H1Z",
  restore: "M1 3H8V10H1ZM3 3V1H10V8H8",
  close: "M1 1L10 10M10 1L1 10",
};

const appWindow = getCurrentWindow();
const themeVars = useThemeVars();
const os = hostOs();

const isMaximized = ref(false);

let stopListening: (() => void) | undefined;

const controls = computed(() => [
  { key: "minimize", glyph: GLYPHS.minimize, run: () => appWindow.minimize() },
  {
    key: isMaximized.value ? "restore" : "maximize",
    glyph: isMaximized.value ? GLYPHS.restore : GLYPHS.maximize,
    run: () => appWindow.toggleMaximize(),
  },
  { key: "close", glyph: GLYPHS.close, run: () => appWindow.close() },
]);

async function updateMaximized() {
  isMaximized.value = await appWindow.isMaximized();
}

onMounted(async () => {
  await updateMaximized();
  stopListening = await appWindow.onResized(() => void updateMaximized());
});

onBeforeUnmount(() => stopListening?.());
</script>

<template>
  <!-- macOS dessine lui-même ses trois boutons, au-dessus du menu -->
  <div v-if="os !== 'macos'" :class="['window-controls', `window-controls--${os}`]">
    <button
      v-for="control in controls"
      :key="control.key"
      :aria-label="$t(`window.${control.key}`)"
      :class="['window-control', { 'window-control--close': control.key === 'close' }]"
      :title="$t(`window.${control.key}`)"
      type="button"
      @click="control.run()">
      <svg aria-hidden="true" class="window-control-glyph" viewBox="0 0 11 11">
        <path :d="control.glyph" />
      </svg>
    </button>
  </div>
</template>

<style lang="scss" scoped>
.window-controls {
  display: flex;
  flex: none;
  align-self: stretch;
}

.window-control {
  position: relative;
  display: grid;
  place-items: center;
  width: 44px;
  padding: 0;
  border: 0;
  background: none;
  color: v-bind("themeVars.textColor2");
  cursor: default;
  transition: background 0.15s ease;

  &:hover,
  &:focus-visible {
    background: v-bind("themeVars.buttonColor2Hover");
    outline: none;
  }

  &:active {
    background: v-bind("themeVars.buttonColor2Pressed");
  }
}

// Windows : le bouton va jusqu'au coin de la fenêtre, même si la barre en est écartée
.window-controls--windows .window-control--close {
  border-radius: 0 v-bind(CORNER) v-bind(CORNER) 0;

  &::before {
    position: absolute;
    inset: -13px -13px 0 0;
    content: "";
  }

  &:hover,
  &:focus-visible {
    background: v-bind(CLOSE_RED);
    color: #fff;
  }
}

.window-controls--linux {
  gap: 10px;
  align-self: center;
  padding: 0 14px 0 4px;

  .window-control {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: v-bind("themeVars.buttonColor2");

    &:hover,
    &:focus-visible {
      background: v-bind("themeVars.buttonColor2Hover");
    }
  }

  .window-control-glyph {
    width: 9px;
    height: 9px;
  }
}

.window-control-glyph {
  width: 11px;
  height: 11px;
  fill: none;
  stroke: currentColor;
}
</style>
