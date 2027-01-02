<script setup lang="ts">
import { computed } from "vue";
import { useDialog } from "naive-ui";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import HSelect from "@/components/c/hSelect.vue";
import HSwitch from "@/components/c/hSwitch.vue";
import HText from "@/components/c/hText.vue";
import ArrivalCommand from "@/components/ArrivalCommand.vue";
import ChoiceGroup from "@/components/ChoiceGroup.vue";
import SettingGroup from "@/components/SettingGroup.vue";
import SettingRow from "@/components/SettingRow.vue";
import GoBackRow from "@/components/settings/GoBackRow.vue";
import CommandList from "@/components/settings/CommandList.vue";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";
import { useTransferStore } from "@/stores/transfer";
import { useUpdateStore } from "@/stores/update";
import { shellArgument, shellCommand } from "@/utils/address";
import type { BaskulConfig } from "@/types/Config";
import type { UpdateChannel } from "@/types/Update";

const config = defineModel<BaskulConfig>("config", { required: true });

const LOG_LEVELS = ["error", "warn", "info", "debug", "trace"];
const CHANNELS: UpdateChannel[] = ["stable", "beta", "alpha"];

const settings = useSettingsStore();
const statusStore = useStatusStore();
const transfer = useTransferStore();
const update = useUpdateStore();
const dialog = useDialog();
const { t } = useI18n();

const info = computed(() => settings.info);
const isRestarting = computed(() => statusStore.phase === "restarting");
const levelOptions = computed(() =>
  LOG_LEVELS.map(value => ({ value, label: t(`settings.advanced.levels.${value}`) }))
);

const channel = computed(() => config.value.updates.channel ?? update.info?.channel ?? "stable");
const channelOptions = computed(() =>
  CHANNELS.map(value => ({ value, label: t(`settings.advanced.channel.names.${value}`) }))
);

function chooseChannel(next: UpdateChannel) {
  if (next === "alpha") {
    confirmAlpha();
  } else {
    config.value.updates.channel = next;
  }
}

function confirmAlpha() {
  dialog.warning({
    title: t("settings.advanced.channel.alphaTitle"),
    content: t("settings.advanced.channel.alphaText"),
    positiveText: t("settings.advanced.channel.alphaConfirm"),
    negativeText: t("common.cancel"),
    onPositiveClick: () => {
      config.value.updates.channel = "alpha";
    },
  });
}

async function chooseImport() {
  const path = await transfer.pickImport();
  if (path) {
    dialog.warning({
      title: t("transfer.confirmTitle"),
      content: t("transfer.confirmText"),
      positiveText: t("transfer.import"),
      negativeText: t("common.cancel"),
      onPositiveClick: () => void transfer.importSettings(path),
    });
  }
}

// "Copier" donne la commande complète, avec le chemin de Baskul sur cette machine
const commands = computed(() => {
  const { os = "", exe } = info.value ?? {};
  const names = statusStore.status?.peers.map(peer => shellArgument(peer.name, os)) ?? [];
  return ["switch here", ...names.map(name => `switch ${name}`), "status"].map(args => ({
    shown: `baskul ${args}`,
    full: shellCommand(exe ?? "baskul", args, os),
  }));
});
</script>

<template>
  <div>
    <setting-group :title="$t('settings.advanced.maintenance')">
      <setting-row
        :help="$t('settings.advanced.updatesHelp')"
        :label="$t('settings.advanced.updates')">
        <h-switch v-model:value="config.updates.check" />
      </setting-row>
      <setting-row
        :help="$t(`settings.advanced.channel.help.${channel}`)"
        :label="$t('settings.advanced.channel.label')">
        <choice-group
          :model-value="channel"
          :options="channelOptions"
          @update:model-value="chooseChannel($event)" />
      </setting-row>
      <go-back-row :channel="channel" />
      <setting-row :label="$t('settings.advanced.logLevel')">
        <h-select v-model:value="config.log.level" class="setting-field" :options="levelOptions" />
      </setting-row>
      <setting-row :help="$t('common.version', { version: info?.version })" label="Baskul">
        <h-button :loading="isRestarting" size="small" @click="statusStore.restart()">
          {{ $t("common.restart") }}
        </h-button>
      </setting-row>
    </setting-group>

    <setting-group :title="$t('settings.advanced.files')">
      <setting-row :label="$t('settings.advanced.configFile')">
        <template #help>
          <span class="mono break-all">{{ info?.path }}</span>
        </template>
        <h-button size="small" @click="settings.openConfigFile()">
          {{ $t("common.openFile") }}
        </h-button>
      </setting-row>
      <setting-row :help="$t('transfer.help')" :label="$t('transfer.label')">
        <h-button
          :loading="transfer.exporting.loading"
          size="small"
          @click="transfer.exportSettings(info?.hostname ?? '')">
          {{ $t("transfer.export") }}
        </h-button>
        <h-button :loading="transfer.importing.loading" size="small" @click="chooseImport()">
          {{ $t("transfer.import") }}
        </h-button>
      </setting-row>
    </setting-group>

    <setting-group :title="$t('settings.advanced.commands')">
      <h-text depth="3" tag="div">{{ $t("settings.advanced.commandsHelp") }}</h-text>
      <command-list :commands="commands" />
      <h-text v-if="info?.exe" class="mono break-all help-text advanced-path" depth="3" tag="div">
        {{ info.exe }}
      </h-text>
      <arrival-command
        v-model:command="config.arrival.command"
        v-model:hide-bubble="config.arrival.hide_bubble" />
    </setting-group>
  </div>
</template>

<style lang="scss" scoped>
.advanced-path {
  margin-top: 8px;
}
</style>
