<script setup lang="ts">
import HButton from "@/components/c/hButton.vue";
import { useCopy } from "@/composables/useCopy";
import { useSceneColors } from "@/composables/useSceneColors";

const { commands } = defineProps<{
  /** `full` : avec le chemin de Baskul, pour être copiée */
  commands: { shown: string; full: string }[];
}>();

const colors = useSceneColors();
const { copy } = useCopy();
</script>

<template>
  <div class="command-list">
    <div v-for="command in commands" :key="command.full" class="command-list-line">
      <span class="command-list-prompt">$</span>
      <span class="mono command-list-text">{{ command.shown }}</span>
      <h-button quaternary size="tiny" :title="command.full" @click="copy(command.full)">
        {{ $t("common.copy") }}
      </h-button>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.command-list {
  margin-top: 12px;
  padding: 8px 8px 8px 16px;
  border-radius: 12px;
  background: v-bind("colors.backdrop");
}

.command-list-line {
  display: flex;
  gap: 12px;
  align-items: center;
  min-height: 32px;
}

.command-list-prompt {
  color: v-bind("colors.accent");
  font-weight: 700;
}

.command-list-text {
  flex: 1;
  min-width: 0;
  color: v-bind("colors.ink");
  font-size: 13px;
  overflow-wrap: anywhere;
}
</style>
