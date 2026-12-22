<script setup lang="ts">
import { useThemeVars } from "naive-ui";
import { IconKeyboard, IconMouse } from "@tabler/icons-vue";
import HIcon from "@/components/c/hIcon.vue";
import HText from "@/components/c/hText.vue";
import SceneCursor from "@/components/scene/SceneCursor.vue";
import SceneScreen from "@/components/scene/SceneScreen.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import { useSceneColors } from "@/composables/useSceneColors";
import type { Role } from "@/types/Config";

const role = defineModel<Role>({ required: true });

const ROLES: Role[] = ["primary", "secondary"];

const themeVars = useThemeVars();
const colors = useSceneColors();
</script>

<template>
  <div :aria-label="$t('settings.machine.aria')" class="role-choice" role="radiogroup">
    <button
      v-for="item in ROLES"
      :key="item"
      :aria-checked="role === item"
      :class="['role-tile', { 'role-tile--on': role === item }]"
      role="radio"
      type="button"
      @click="role = item">
      <scene-stage class="role-stage">
        <span class="role-machine">
          <scene-screen class="role-screen" is-lit />
          <span class="role-devices">
            <h-icon :size="22"><icon-keyboard /></h-icon>
            <h-icon :size="18"><icon-mouse /></h-icon>
          </span>
        </span>
        <span class="role-machine">
          <scene-screen class="role-screen" />
        </span>
        <scene-cursor class="role-cursor" :size="22" />
        <span :class="['role-you', `role-you--${item}`]" />
      </scene-stage>
      <span class="role-text">
        <h-text strong tag="div">{{ $t(`settings.machine.${item}`) }}</h-text>
        <h-text class="help-text" depth="3" tag="div">
          {{ $t(`settings.machine.${item}Desc`) }}
        </h-text>
      </span>
    </button>
  </div>
</template>

<style lang="scss" scoped>
.role-choice {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 12px;
}

.role-tile {
  display: flex;
  flex-direction: column;
  padding: 6px;
  border: 0;
  border-radius: 14px;
  background: none;
  box-shadow: inset 0 0 0 1px v-bind("themeVars.borderColor");
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition:
    box-shadow 0.2s ease,
    background 0.2s ease;

  &:hover,
  &:focus-visible {
    box-shadow: inset 0 0 0 1.5px v-bind("colors.line");
    outline: none;
  }
}

.role-tile--on,
.role-tile--on:hover,
.role-tile--on:focus-visible {
  background: v-bind("colors.tint");
  box-shadow: inset 0 0 0 2px v-bind("colors.accent");
}

.role-stage {
  display: flex;
  gap: 8px;
  align-items: flex-start;
  justify-content: center;
  height: 124px;
  padding-top: 22px;
  box-sizing: border-box;
}

.role-machine {
  display: flex;
  flex-direction: column;
  align-items: center;
}

.role-screen {
  width: 92px;
  height: 58px;
  border-radius: 8px;
}

.role-devices {
  display: flex;
  gap: 5px;
  align-items: center;
  margin-top: 8px;
  color: v-bind("colors.accent");
}

.role-cursor {
  position: absolute;
  top: 46px;
  left: calc(50% - 40px);
}

// Le cadre montre laquelle des deux est cette machine
.role-you {
  position: absolute;
  top: 16px;
  width: 104px;
  height: 70px;
  box-sizing: border-box;
  border: 2px dashed v-bind("colors.accent");
  border-radius: 12px;
}

.role-you--primary {
  right: calc(50% - 2px);
}

.role-you--secondary {
  left: calc(50% - 2px);
}

.role-text {
  padding: 10px 10px 8px;
}
</style>
