<script setup lang="ts">
import { useI18n } from "vue-i18n";
import HTag from "@/components/c/hTag.vue";
import HText from "@/components/c/hText.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import SceneScreen from "@/components/scene/SceneScreen.vue";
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

/** L'écran se remplit avec le téléchargement */
function fillOf(machine: MachineUpdate) {
  if (hasStopped(machine) || machine.step === "failed" || machine.step === "manual") {
    return 0;
  }
  if (machine.step === "preparing") {
    return machine.total ? machine.done / machine.total : 0;
  }
  return 1;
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
  <expand-transition>
    <div v-if="machines.length">
      <div class="machine-updates">
        <div v-for="machine in machines" :key="machine.name" class="machine-update">
          <scene-screen
            :class="[
              'machine-update-screen',
              { 'machine-update-screen--busy': machine.step === 'installing' },
            ]"
            :fill="fillOf(machine)"
            :is-offline="machine.step === 'failed' || hasStopped(machine)" />
          <h-text class="machine-update-name" strong>{{ machine.name }}</h-text>
          <h-tag :bordered="false" round size="small" :type="tagType(machine)">
            {{ label(machine) }}
          </h-tag>
          <h-text v-if="machine.step === 'failed'" class="small-text break-all" depth="3">
            {{ machine.message }}
          </h-text>
        </div>
      </div>
    </div>
  </expand-transition>
</template>

<style lang="scss" scoped>
.machine-updates {
  display: flex;
  flex-wrap: wrap;
  gap: 14px 18px;
  padding-top: 14px;
}

.machine-update {
  display: flex;
  flex-direction: column;
  gap: 5px;
  align-items: flex-start;
  max-width: 180px;
}

.machine-update-screen {
  width: 132px;
  height: 82px;
}

.machine-update-screen--busy {
  animation: machine-update-pulse 1.4s ease-in-out infinite;
}

.machine-update-name {
  margin-top: 3px;
}

@keyframes machine-update-pulse {
  50% {
    opacity: 0.55;
  }
}

@media (prefers-reduced-motion: reduce) {
  .machine-update-screen--busy {
    animation: none;
  }
}
</style>
