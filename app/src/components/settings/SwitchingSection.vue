<script setup lang="ts">
import { computed } from "vue";
import HAlert from "@/components/c/hAlert.vue";
import HSwitch from "@/components/c/hSwitch.vue";
import HText from "@/components/c/hText.vue";
import HotkeyInput from "@/components/HotkeyInput.vue";
import LayoutEditor from "@/components/LayoutEditor.vue";
import LinuxNotice from "@/components/LinuxNotice.vue";
import NumberInput from "@/components/NumberInput.vue";
import ProgramsRow from "@/components/ProgramsRow.vue";
import PositionPicker from "@/components/PositionPicker.vue";
import SettingGroup from "@/components/SettingGroup.vue";
import SettingRow from "@/components/SettingRow.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import { useMachines } from "@/composables/useMachines";
import { useSettingsStore } from "@/stores/settings";
import type { BaskulConfig } from "@/types/Config";

const config = defineModel<BaskulConfig>("config", { required: true });

const settings = useSettingsStore();
const { peers } = useMachines();

const os = computed(() => settings.info?.os ?? "");
const hasEdgeSwitching = computed(() => config.value.screen.edge_switching);
// Sans bascule par les bords, seuls les raccourcis mènent d'une machine à l'autre
const isMissingHotkey = computed(
  () => !config.value.hotkeys.switch_to_secondary || !config.value.hotkeys.return_to_primary
);
</script>

<template>
  <div>
    <linux-notice />
    <setting-group :title="$t('settings.layout.title')">
      <h-text class="switching-help" depth="3" tag="div">{{ $t("settings.layout.help") }}</h-text>
      <layout-editor
        v-model="config.layout.machines"
        :corner-size="config.screen.corner_size"
        :has-edges="hasEdgeSwitching"
        :new-side="config.screen.secondary_position"
        :os="os"
        :peers="peers"
        :primary-name="config.name || settings.info?.hostname || ''" />
      <setting-row
        :help="$t('settings.switching.positionHelp')"
        :label="$t('settings.switching.position')">
        <position-picker v-model="config.screen.secondary_position" />
      </setting-row>
    </setting-group>

    <setting-group :title="$t('settings.switching.edgesTitle')">
      <setting-row
        :help="$t('settings.switching.edgesHelp')"
        :label="$t('settings.switching.edges')">
        <h-switch v-model:value="config.screen.edge_switching" />
      </setting-row>
      <expand-transition>
        <div v-if="!hasEdgeSwitching && isMissingHotkey" class="switching-alert">
          <h-alert type="warning">{{ $t("settings.switching.hotkeysNeeded") }}</h-alert>
        </div>
      </expand-transition>
      <setting-row
        :disabled="!hasEdgeSwitching"
        :help="$t('settings.switching.cornersHelp')"
        :label="$t('settings.switching.corners')">
        <number-input
          v-model="config.screen.corner_size"
          :disabled="!hasEdgeSwitching"
          :max="500"
          :min="0"
          :precision="0"
          suffix="px" />
      </setting-row>
      <programs-row
        v-model="config.screen.pause_edges_for"
        :help="$t('settings.pause.help')"
        :label="$t('settings.pause.label')" />
    </setting-group>

    <setting-group :title="$t('settings.switching.hotkeysTitle')">
      <setting-row
        :help="$t('settings.switching.goToSecondaryHelp')"
        :label="$t('settings.switching.goToSecondary')">
        <hotkey-input v-model="config.hotkeys.switch_to_secondary" :os="os" />
      </setting-row>
      <setting-row
        :help="$t('settings.switching.returnHereHelp')"
        :label="$t('settings.switching.returnHere')">
        <hotkey-input v-model="config.hotkeys.return_to_primary" :os="os" />
      </setting-row>
      <setting-row :help="$t('settings.switching.nextHelp')" :label="$t('settings.switching.next')">
        <hotkey-input v-model="config.hotkeys.next_machine" :os="os" />
      </setting-row>
      <setting-row :help="$t('settings.switching.lockHelp')" :label="$t('settings.switching.lock')">
        <hotkey-input v-model="config.hotkeys.toggle_lock" :os="os" />
      </setting-row>
    </setting-group>
  </div>
</template>

<style lang="scss" scoped>
.switching-help {
  margin-bottom: 12px;
}

.switching-alert {
  padding: 4px 0 8px;
}
</style>
