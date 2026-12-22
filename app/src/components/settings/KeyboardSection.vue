<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import HText from "@/components/c/hText.vue";
import ChoiceGroup from "@/components/ChoiceGroup.vue";
import LinuxNotice from "@/components/LinuxNotice.vue";
import SettingGroup from "@/components/SettingGroup.vue";
import SettingRow from "@/components/SettingRow.vue";
import KeyboardPicture from "@/components/settings/KeyboardPicture.vue";
import { useMachines } from "@/composables/useMachines";
import { useSettingsStore } from "@/stores/settings";
import type { BaskulConfig } from "@/types/Config";
import type { ChoiceOption } from "@/types/Choice";

const config = defineModel<BaskulConfig>("config", { required: true });

const settings = useSettingsStore();
const { isPrimary, self, active, peers } = useMachines();
const { t } = useI18n();

const mediaKeyOptions = computed<ChoiceOption<BaskulConfig["keyboard"]["media_keys"]>[]>(() => [
  { value: "cursor", label: t("settings.keyboard.cursorMachine") },
  { value: "primary", label: t("settings.keyboard.primaryMachine") },
  { value: "secondary", label: t("settings.keyboard.secondaryMachine") },
]);
const isoSwapOptions = computed<ChoiceOption<BaskulConfig["keyboard"]["iso_swap"]>[]>(() => [
  { value: "auto", label: t("settings.advanced.auto") },
  { value: "on", label: t("settings.advanced.swap") },
  { value: "off", label: t("settings.advanced.noSwap") },
]);
const mediaTarget = computed(() => {
  const targets = {
    cursor: active.value?.name,
    primary: self.value.name,
    secondary: peers.value[0]?.name ?? t("home.client"),
  };
  return targets[config.value.keyboard.media_keys] ?? self.value.name;
});
const remapCount = computed(() => Object.keys(config.value.keyboard.remap).length);
</script>

<template>
  <div>
    <linux-notice />
    <setting-group :title="$t('settings.keyboard.keys')">
      <transition mode="out-in" name="fade">
        <keyboard-picture v-if="isPrimary" key="media" highlight="media" :target="mediaTarget" />
        <keyboard-picture
          v-else
          key="iso"
          highlight="iso"
          :is-swapped="config.keyboard.iso_swap === 'on'" />
      </transition>
      <setting-row
        :help="$t('settings.keyboard.mediaKeysHelp')"
        :label="$t('settings.keyboard.mediaKeys')"
        machine="primary">
        <choice-group v-model="config.keyboard.media_keys" :options="mediaKeyOptions" />
      </setting-row>
      <setting-row
        :help="$t('settings.keyboard.remapHelp')"
        :label="$t('settings.keyboard.remap')"
        machine="secondary">
        <h-text depth="3">{{ $t("settings.keyboard.rules", remapCount) }}</h-text>
        <h-button size="small" @click="settings.openConfigFile()">
          {{ $t("common.openFile") }}
        </h-button>
      </setting-row>
      <setting-row
        :help="$t('settings.advanced.isoSwapHelp')"
        :label="$t('settings.advanced.isoSwap')"
        machine="secondary"
        os="macos">
        <choice-group v-model="config.keyboard.iso_swap" :options="isoSwapOptions" />
      </setting-row>
    </setting-group>
  </div>
</template>
