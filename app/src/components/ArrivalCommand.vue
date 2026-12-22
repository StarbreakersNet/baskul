<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import HFlex from "@/components/c/hFlex.vue";
import HInput from "@/components/c/hInput.vue";
import HSwitch from "@/components/c/hSwitch.vue";
import HText from "@/components/c/hText.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import SettingRow from "@/components/SettingRow.vue";
import { useArrivalStore } from "@/stores/arrival";
import type { ArrivalTest } from "@/types/Arrival";

const command = defineModel<string>("command", { required: true });
const hideBubble = defineModel<boolean>("hideBubble", { required: true });

const arrivalStore = useArrivalStore();
const { t, locale } = useI18n();

const lastTest = ref<ArrivalTest | null>(null);

const isEmpty = computed(() => !command.value.trim());
const outcome = computed(() => (lastTest.value ? describeTest(lastTest.value) : ""));

function percent(fraction: number) {
  return fraction.toLocaleString(locale.value, { style: "percent", maximumFractionDigits: 1 });
}

function describeTest(test: ArrivalTest) {
  switch (test.result) {
    case "spot": {
      const spot = { x: percent(test.x), y: percent(test.y), ms: test.ms };
      return test.display
        ? t("settings.arrival.spotOnDisplay", { ...spot, display: test.display })
        : t("settings.arrival.spot", spot);
    }
    case "unknownDisplay":
      return t("settings.arrival.unknownDisplay", { display: test.display });
    case "timeout":
      return t("settings.arrival.timeout", { ms: test.ms });
    case "noAnswer":
      return t("settings.arrival.noAnswer", { code: test.code ?? "?" });
    case "unreadable":
      return t("settings.arrival.unreadable", { output: test.output.trim() });
    case "launchFailed":
      return t("settings.arrival.launchFailed", { error: test.error });
  }
}

async function tryCommand() {
  lastTest.value = await arrivalStore.test(command.value);
}

watch(command, () => {
  lastTest.value = null;
});
</script>

<template>
  <setting-row :help="$t('settings.arrival.help')" :label="$t('settings.arrival.label')">
    <div class="arrival-command">
      <h-flex align="center" :size="8" :wrap="false">
        <h-input
          v-model:value="command"
          class="mono"
          :input-props="{ spellcheck: false }"
          :placeholder="$t('settings.arrival.placeholder')"
          size="small" />
        <h-button
          :disabled="isEmpty"
          :loading="arrivalStore.testing.loading"
          size="small"
          :title="$t('settings.arrival.testHint')"
          @click="tryCommand()">
          {{ $t("settings.arrival.test") }}
        </h-button>
      </h-flex>
      <expand-transition>
        <div v-if="outcome" class="arrival-command-outcome">
          <h-text
            class="help-text arrival-command-text"
            :type="lastTest?.result === 'spot' ? 'success' : 'warning'">
            {{ outcome }}
          </h-text>
        </div>
      </expand-transition>
    </div>
  </setting-row>
  <setting-row
    :help="$t('settings.arrival.hideBubbleHelp')"
    :label="$t('settings.arrival.hideBubble')"
    :show="!isEmpty">
    <h-switch v-model:value="hideBubble" />
  </setting-row>
</template>

<style lang="scss" scoped>
.arrival-command {
  width: 400px;
  max-width: 100%;
}

.arrival-command-outcome {
  padding-top: 6px;
}

.arrival-command-text {
  overflow-wrap: anywhere;
}
</style>
