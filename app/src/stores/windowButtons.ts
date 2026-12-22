import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { daemonClient } from "@/utils/daemonClient";
import { hostOs } from "@/utils/os";
import { DEFAULT_LAYOUT, parseButtonLayout } from "@/utils/windowButtons";

// macOS dessine lui-même ses boutons ; ceux de Linux attendent le réglage du bureau
const INITIAL_LAYOUT = ":";

export const useWindowButtonsStore = defineStore("windowButtons", () => {
  const os = hostOs();

  const layout = ref(os === "windows" ? DEFAULT_LAYOUT : INITIAL_LAYOUT);
  const buttons = computed(() => parseButtonLayout(layout.value));
  /** Des boutons sont posés en haut du menu : ceux de macOS, ou ceux de gauche sous Linux */
  const isOnMenu = computed(() => os === "macos" || buttons.value.left.length > 0);

  async function refresh() {
    if (os === "linux") {
      try {
        layout.value = (await daemonClient.windowButtonLayout()) ?? DEFAULT_LAYOUT;
      } catch (error) {
        console.error(error);
        layout.value = DEFAULT_LAYOUT;
      }
    }
  }

  return { buttons, isOnMenu, refresh };
});
