<script setup lang="ts">
import { computed } from "vue";
import HSwitch from "@/components/c/hSwitch.vue";
import HText from "@/components/c/hText.vue";
import NumberInput from "@/components/NumberInput.vue";
import SettingGroup from "@/components/SettingGroup.vue";
import SettingRow from "@/components/SettingRow.vue";
import ClipboardPicture from "@/components/settings/ClipboardPicture.vue";
import { useMachines } from "@/composables/useMachines";
import type { BaskulConfig } from "@/types/Config";

const config = defineModel<BaskulConfig>("config", { required: true });

const { self, peers } = useMachines();

const isOff = computed(() => !config.value.clipboard.enabled);
const areFilesOff = computed(() => isOff.value || !config.value.clipboard.files);
</script>

<template>
  <div>
    <setting-group :title="$t('settings.clipboard.what')">
      <clipboard-picture
        v-model="config.clipboard"
        :from="self.name"
        :to="peers[0]?.name ?? $t('home.emptySeat')" />
      <h-text class="help-text" depth="3" tag="div">
        {{ $t("settings.clipboard.pictureHelp") }}
      </h-text>
      <setting-row :label="$t('settings.clipboard.share')">
        <h-switch v-model:value="config.clipboard.enabled" />
      </setting-row>
      <setting-row :disabled="isOff" :label="$t('settings.clipboard.images')">
        <h-switch v-model:value="config.clipboard.images" :disabled="isOff" />
      </setting-row>
      <setting-row
        :disabled="isOff"
        :help="$t('settings.clipboard.htmlHelp')"
        :label="$t('settings.clipboard.html')">
        <h-switch v-model:value="config.clipboard.html" :disabled="isOff" />
      </setting-row>
      <setting-row
        :disabled="isOff"
        :help="$t('settings.clipboard.filesHelp')"
        :label="$t('settings.clipboard.files')">
        <h-switch v-model:value="config.clipboard.files" :disabled="isOff" />
      </setting-row>
      <setting-row
        :disabled="isOff"
        :help="$t('settings.clipboard.sensitiveHelp')"
        :label="$t('settings.clipboard.sensitive')">
        <h-switch v-model:value="config.clipboard.skip_sensitive" :disabled="isOff" />
      </setting-row>
    </setting-group>

    <setting-group :title="$t('settings.clipboard.limits')">
      <setting-row
        :disabled="isOff"
        :help="$t('settings.clipboard.maxSizeHelp')"
        :label="$t('settings.clipboard.maxSize')">
        <number-input
          v-model="config.clipboard.max_size_mb"
          :disabled="isOff"
          :max="1024"
          :min="1"
          :precision="0"
          :suffix="$t('settings.clipboard.mb')" />
      </setting-row>
      <setting-row :disabled="areFilesOff" :label="$t('settings.clipboard.maxFiles')">
        <number-input
          v-model="config.clipboard.max_files_mb"
          :disabled="areFilesOff"
          :max="65536"
          :min="1"
          :precision="0"
          :suffix="$t('settings.clipboard.mb')" />
      </setting-row>
    </setting-group>
  </div>
</template>
