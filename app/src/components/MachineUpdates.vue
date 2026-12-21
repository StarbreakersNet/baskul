<script setup lang="ts">
import { useI18n } from "vue-i18n";
import HFlex from "@/components/c/hFlex.vue";
import HTag from "@/components/c/hTag.vue";
import HText from "@/components/c/hText.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import type { MachineUpdate } from "@/types/Update";

const { machines, isStopped = false } = defineProps<{
  machines: MachineUpdate[];
  /** Mise à jour arrêtée avant l'installation */
  isStopped?: boolean;
}>();

const TAG_TYPES = {
  preparing: "info",
  ready: "info",
  installing: "info",
  updated: "success",
  manual: "warning",
  failed: "error",
} as const;

const { t } = useI18n();

function hasStopped(machine: MachineUpdate) {
  return isStopped && (machine.step === "preparing" || machine.step === "ready");
}

function tagType(machine: MachineUpdate) {
  return hasStopped(machine) ? "default" : TAG_TYPES[machine.step];
}

function label(machine: MachineUpdate) {
  if (hasStopped(machine)) {
    return t("update.all.stopped");
  }
  if (machine.step === "preparing") {
    return machine.total
      ? t("update.all.downloading", { percent: Math.round((machine.done / machine.total) * 100) })
      : t("update.all.waiting");
  }
  return t(`update.all.${machine.step}`);
}
</script>

<template>
  <expand-transition group>
    <div v-for="machine in machines" :key="machine.name" class="machine-updates-row">
      <h-flex align="center" :size="8">
        <h-text strong>{{ machine.name }}</h-text>
        <h-tag :bordered="false" round size="small" :type="tagType(machine)">
          {{ label(machine) }}
        </h-tag>
      </h-flex>
      <expand-transition>
        <h-text v-if="machine.step === 'failed'" class="small-text break-all" depth="3" tag="div">
          {{ machine.message }}
        </h-text>
      </expand-transition>
    </div>
  </expand-transition>
</template>

<style lang="scss" scoped>
.machine-updates-row {
  padding-top: 8px;
}
</style>
