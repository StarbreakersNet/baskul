<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import HAlert from "@/components/c/hAlert.vue";
import HButton from "@/components/c/hButton.vue";
import HFlex from "@/components/c/hFlex.vue";
import HText from "@/components/c/hText.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import MachineUpdates from "@/components/MachineUpdates.vue";
import { useUpdateInstall } from "@/composables/useUpdateInstall";
import { useUpdateStore } from "@/stores/update";
import { capitalize } from "@/utils/text";

interface BannerView {
  type: "success" | "info" | "warning" | "error";
  title: string;
  text: string;
}

const update = useUpdateStore();
const { install, installAll } = useUpdateInstall();
const { t } = useI18n();

const readyVersion = computed(() => {
  const info = update.info;
  return info?.state === "ready" || info?.state === "installing" ? info.version : null;
});
const isInstalling = computed(() => update.info?.state === "installing");
const canUpdateAll = computed(() => !!update.all?.available && !isInstalling.value);
const hasFailed = computed(() => update.all?.phase === "failed");
const machines = computed(() =>
  update.isUpdatingAll || hasFailed.value ? (update.all?.machines ?? []) : []
);
const view = computed(describeBanner);

function describeBanner(): BannerView | null {
  if (update.isUpdatingAll) {
    const isPreparing = update.all?.phase === "preparing";
    return {
      type: "info",
      title: t("update.all.runningTitle"),
      text: t(isPreparing ? "update.all.preparingText" : "update.all.installingText"),
    };
  }
  if (hasFailed.value) {
    return {
      type: "error",
      title: t("update.all.failedTitle"),
      text: capitalize(update.all?.error ?? ""),
    };
  }
  if (readyVersion.value) {
    return {
      type: "success",
      title: t("update.readyTitle", { version: readyVersion.value }),
      text: t(canUpdateAll.value ? "update.all.readyText" : "update.readyText"),
    };
  }
  return canUpdateAll.value
    ? {
        type: "warning",
        title: t("update.all.outdatedTitle"),
        text: t("update.all.outdatedText", { names: update.all?.outdated.join(", ") }),
      }
    : null;
}
</script>

<template>
  <expand-transition>
    <div v-if="view" class="update-banner">
      <h-alert :title="view.title" :type="view.type">
        <h-flex align="center" justify="space-between" :size="12">
          <h-text class="update-banner-text">{{ view.text }}</h-text>
          <transition name="fade">
            <h-flex v-if="!update.isUpdatingAll" :size="8">
              <h-button
                v-if="readyVersion"
                :loading="isInstalling"
                size="small"
                :type="canUpdateAll ? 'default' : 'primary'"
                @click="install()">
                {{ canUpdateAll ? $t("update.all.onlyHere") : $t("update.restart") }}
              </h-button>
              <h-button
                v-if="canUpdateAll"
                :loading="update.launching.loading"
                size="small"
                type="primary"
                @click="installAll()">
                {{ $t("update.all.start") }}
              </h-button>
            </h-flex>
          </transition>
        </h-flex>
        <machine-updates :is-stopped="hasFailed" :machines="machines" />
      </h-alert>
    </div>
  </expand-transition>
</template>

<style lang="scss" scoped>
// Marge en padding : elle grandit avec le bandeau au lieu d'apparaître d'un coup
.update-banner {
  padding-bottom: 16px;
}

.update-banner-text {
  flex: 1;
  min-width: 220px;
}
</style>
