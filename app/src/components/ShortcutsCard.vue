<script setup lang="ts">
import { computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import HCard from "@/components/c/hCard.vue";
import HText from "@/components/c/hText.vue";
import InfoRow from "@/components/InfoRow.vue";
import KeyCaps from "@/components/KeyCaps.vue";
import type { BaskulConfig } from "@/types/Config";

const { config } = defineProps<{
  config: BaskulConfig;
}>();

const router = useRouter();
const { t } = useI18n();

const hotkeys = computed(() => [
  { label: t("home.goToSecondary"), keys: config.hotkeys.switch_to_secondary },
  { label: t("home.returnHere"), keys: config.hotkeys.return_to_primary },
  { label: t("home.nextMachine"), keys: config.hotkeys.next_machine },
  { label: t("home.lockCursor"), keys: config.hotkeys.toggle_lock },
]);
const edgesText = computed(() => {
  const machineCount = config.layout.machines.length;
  if (!config.screen.edge_switching) {
    return t("home.edgesOff");
  }
  return machineCount ? t("home.edgesGrid", { n: machineCount }, machineCount) : t("home.edgesOn");
});

function editSettings() {
  router.push({ name: "settings-switching" });
}
</script>

<template>
  <h-card size="small" :title="$t('home.shortcuts')">
    <template #header-extra>
      <h-button text type="primary" @click="editSettings()">{{ $t("common.edit") }}</h-button>
    </template>
    <info-row v-for="hotkey in hotkeys" :key="hotkey.label" :label="hotkey.label">
      <key-caps v-if="hotkey.keys" :hotkey="hotkey.keys" />
      <h-text v-else depth="3">{{ $t("common.none") }}</h-text>
    </info-row>
    <info-row :label="$t('home.screenEdges')">{{ edgesText }}</info-row>
  </h-card>
</template>
