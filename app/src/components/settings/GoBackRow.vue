<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import SettingRow from "@/components/SettingRow.vue";
import { useUpdateInstall } from "@/composables/useUpdateInstall";
import { useUpdateStore } from "@/stores/update";
import type { UpdateChannel } from "@/types/Update";

const { channel } = defineProps<{
  /** Canal choisi dans la page, peut-être pas encore enregistré */
  channel: UpdateChannel;
}>();

const update = useUpdateStore();
const { goBack } = useUpdateInstall();
const { t } = useI18n();

const isShown = computed(
  () => !!update.info?.goBackVersion && update.info.channel === channel && !update.isUpdatingAll
);
// Gardée pendant que la ligne se replie
const version = computed<string>(previous => update.info?.goBackVersion ?? previous ?? "");
const isInProgress = computed(() =>
  ["downloading", "installing"].includes(update.info?.state ?? "")
);
const isDisabled = computed(() => update.info?.state === "checking");
const help = computed(describeStep);

function describeStep() {
  const info = update.info;
  switch (info?.state) {
    case "downloading":
    case "installing":
      return t(`update.${info.state}`, { version: info.version });
    case "error":
      return t("update.error", { message: info.message });
    default:
      return channel === "alpha"
        ? undefined
        : t(`update.goBack.keep.${channel}`, { version: info?.current ?? "" });
  }
}
</script>

<template>
  <setting-row :help="help" :label="$t('update.goBack.label')" :show="isShown">
    <h-button
      :disabled="isDisabled"
      :loading="isInProgress || update.goingBack.loading"
      size="small"
      @click="goBack(version)">
      {{ $t("update.goBack.action", { version }) }}
    </h-button>
  </setting-row>
</template>
