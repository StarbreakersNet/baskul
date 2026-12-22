<script setup lang="ts">
import { computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import HCard from "@/components/c/hCard.vue";
import HText from "@/components/c/hText.vue";
import InfoRow from "@/components/InfoRow.vue";
import { useCopy } from "@/composables/useCopy";
import { osLabel } from "@/utils/os";
import type { BaskulConfig } from "@/types/Config";
import type { DaemonInfo } from "@/types/Daemon";

const { config, info } = defineProps<{
  config: BaskulConfig;
  info: DaemonInfo;
}>();

const router = useRouter();
const { copy } = useCopy();
const { t } = useI18n();

const isPrimary = computed(() => config.role === "primary");
const connectionText = computed(() => {
  const { listen, connect } = config.network;
  if (isPrimary.value) {
    return t("home.listensOn", { address: listen });
  }
  return connect ? t("home.connectsTo", { address: connect }) : t("home.findsPrimary");
});

function editSettings() {
  router.push({ name: "settings-machine" });
}
</script>

<template>
  <h-card size="small" :title="$t('home.thisMachine')">
    <template #header-extra>
      <h-button text type="primary" @click="editSettings()">{{ $t("common.edit") }}</h-button>
    </template>
    <info-row :label="$t('home.role')">
      {{ isPrimary ? $t("home.rolePrimary") : $t("home.roleSecondary") }}
    </info-row>
    <info-row :label="$t('home.system')">{{ osLabel(info.os) }}</info-row>
    <info-row v-if="info.address" :label="$t('home.ipAddress')">
      <h-text class="mono">{{ info.address }}</h-text>
      <h-button size="tiny" @click="copy(info.address)">{{ $t("common.copy") }}</h-button>
    </info-row>
    <info-row :label="$t('home.connection')">{{ connectionText }}</info-row>
    <info-row :label="$t('home.version')">{{ info.version }}</info-row>
  </h-card>
</template>
