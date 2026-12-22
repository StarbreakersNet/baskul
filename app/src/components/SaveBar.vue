<script setup lang="ts">
import { computed } from "vue";
import { useThemeVars } from "naive-ui";
import HButton from "@/components/c/hButton.vue";
import HText from "@/components/c/hText.vue";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";

const settings = useSettingsStore();
const statusStore = useStatusStore();
const themeVars = useThemeVars();

const isRestarting = computed(() => statusStore.phase === "restarting");
const isBusy = computed(() => settings.saving.loading || isRestarting.value);
const isShown = computed(() => settings.config !== null && (settings.isDirty || isBusy.value));
</script>

<template>
  <transition name="save-bar">
    <div v-if="isShown" class="save-bar" role="status">
      <h-text class="save-bar-text" strong>
        {{ isBusy ? $t("layout.restartingWith") : $t("layout.unsaved") }}
      </h-text>
      <h-button :disabled="isBusy" quaternary @click="settings.reset()">
        {{ $t("common.cancel") }}
      </h-button>
      <h-button :loading="isBusy" type="primary" @click="settings.save()">
        {{ $t("layout.saveRestart") }}
      </h-button>
    </div>
  </transition>
</template>

<style lang="scss" scoped>
.save-bar {
  position: absolute;
  right: 24px;
  bottom: 18px;
  left: 24px;
  z-index: 5;
  display: flex;
  gap: 8px;
  align-items: center;
  max-width: 620px;
  margin: 0 auto;
  padding: 8px 8px 8px 18px;
  border: 1px solid v-bind("themeVars.borderColor");
  border-radius: 14px;
  background: v-bind("themeVars.popoverColor");
  box-shadow: v-bind("themeVars.boxShadow2");
}

.save-bar-text {
  flex: 1;
  min-width: 0;
}

.save-bar-enter-active,
.save-bar-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.35s cubic-bezier(0.22, 0.9, 0.3, 1);
}

.save-bar-enter-from,
.save-bar-leave-to {
  opacity: 0;
  transform: translateY(24px);
}

@media (prefers-reduced-motion: reduce) {
  .save-bar-enter-active,
  .save-bar-leave-active {
    transition: none;
  }
}
</style>
