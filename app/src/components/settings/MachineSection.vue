<script setup lang="ts">
import HInput from "@/components/c/hInput.vue";
import SettingGroup from "@/components/SettingGroup.vue";
import SettingRow from "@/components/SettingRow.vue";
import ConnectionSection from "@/components/settings/ConnectionSection.vue";
import RoleChoice from "@/components/settings/RoleChoice.vue";
import { useSettingsStore } from "@/stores/settings";
import type { BaskulConfig } from "@/types/Config";

const config = defineModel<BaskulConfig>("config", { required: true });

const settings = useSettingsStore();
</script>

<template>
  <div>
    <setting-group :title="$t('settings.machine.title')">
      <role-choice v-model="config.role" />
      <setting-row :help="$t('settings.machine.nameHelp')" :label="$t('settings.machine.name')">
        <h-input
          v-model:value="config.name"
          class="setting-field"
          :placeholder="settings.info?.hostname" />
      </setting-row>
    </setting-group>
    <connection-section v-model:config="config" />
  </div>
</template>
