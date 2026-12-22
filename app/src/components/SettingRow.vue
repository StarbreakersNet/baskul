<script setup lang="ts">
import { computed, inject } from "vue";
import { useThemeVars } from "naive-ui";
import HFlex from "@/components/c/hFlex.vue";
import HTag from "@/components/c/hTag.vue";
import HText from "@/components/c/hText.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import { OS_KEY, ROLE_KEY } from "@/utils/injectionKeys";
import { osLabel } from "@/utils/os";
import type { Role } from "@/types/Config";

const {
  label,
  help,
  machine,
  os,
  disabled = false,
  show = true,
} = defineProps<{
  label: string;
  help?: string;
  /** La ligne n'apparaît que pour ce rôle */
  machine?: Role;
  /** Réglage propre à ce système : grisé sur les autres */
  os?: string;
  disabled?: boolean;
  /** À la place d'un `v-if` sur la ligne : elle apparaît et disparaît en s'animant */
  show?: boolean;
}>();

defineSlots<{
  default(): unknown;
  help?(): unknown;
}>();

const role = inject(ROLE_KEY);
const currentOs = inject(OS_KEY);
const themeVars = useThemeVars();

const isShown = computed(() => show && (!machine || role?.value === machine));
const isOtherOs = computed(() => !!os && currentOs?.value !== os);
const osName = computed(() => osLabel(os ?? ""));
</script>

<template>
  <expand-transition>
    <div v-if="isShown" :class="['setting-row', { 'setting-row--off': disabled || isOtherOs }]">
      <div class="setting-row-line">
        <div class="setting-row-text">
          <h-flex align="center" :size="8">
            <h-text strong>{{ label }}</h-text>
            <h-tag v-if="os" :bordered="false" size="small" :type="isOtherOs ? 'default' : 'info'">
              {{ isOtherOs ? $t("common.osOnly", { os: osName }) : osName }}
            </h-tag>
          </h-flex>
          <h-text v-if="help || $slots.help" class="help-text" depth="3" tag="div">
            <slot name="help">{{ help }}</slot>
          </h-text>
        </div>
        <div class="setting-row-control" :inert="isOtherOs || undefined">
          <slot />
        </div>
      </div>
    </div>
  </expand-transition>
</template>

<style lang="scss" scoped>
.setting-row {
  padding: 13px 0;
  container-type: inline-size;
  transition: opacity 0.15s;

  & + & {
    border-top: 1px solid v-bind("themeVars.dividerColor");
  }
}

.setting-row-line {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 28px;
  align-items: center;
  justify-content: space-between;
}

.setting-row-text {
  flex: 1 1 220px;
  min-width: 0;
}

.setting-row-control {
  display: flex;
  flex: 0 1 auto;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  justify-content: flex-end;
  max-width: 100%;
  margin-left: auto;
}

.setting-row--off {
  opacity: 0.45;
}

@container (max-width: 520px) {
  .setting-row-line {
    flex-direction: column;
    align-items: stretch;
  }

  .setting-row-text {
    flex: none;
  }

  .setting-row-control {
    justify-content: flex-start;
    margin-left: 0;
  }
}
</style>
