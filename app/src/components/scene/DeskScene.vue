<script setup lang="ts">
import { computed } from "vue";
import HIcon from "@/components/c/hIcon.vue";
import SceneCursor from "@/components/scene/SceneCursor.vue";
import SceneScreen from "@/components/scene/SceneScreen.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import { useSceneColors } from "@/composables/useSceneColors";
import { deskBounds, deskEdges } from "@/utils/desk";
import { osIcon } from "@/utils/os";
import type { DeskMachine } from "@/types/Scene";

const {
  machines,
  active,
  hasEdges = true,
  isCompact = false,
} = defineProps<{
  machines: DeskMachine[];
  /** Clé de la machine où agissent le clavier et la souris */
  active: string | null;
  /** Bascule par les bords : ils s'allument entre deux machines voisines */
  hasEdges?: boolean;
  /** Vignette : ni noms ni choix */
  isCompact?: boolean;
}>();

const emit = defineEmits<{
  chosen: [machine: DeskMachine];
}>();

const colors = useSceneColors();

const bounds = computed(() => deskBounds(machines));
const edges = computed(() => deskEdges(machines));
const activeMachine = computed(() => machines.find(machine => machine.key === active));
const deskStyle = computed(() => ({
  "--columns": bounds.value.columns,
  "--rows": bounds.value.rows,
}));

function placeOf(machine: DeskMachine) {
  return { "--x": machine.x - bounds.value.x0, "--y": machine.y - bounds.value.y0 };
}

function choose(machine: DeskMachine) {
  if (machine.target) {
    emit("chosen", machine);
  }
}
</script>

<template>
  <scene-stage :class="['desk', { 'desk--compact': isCompact }]">
    <div class="desk-room">
      <div class="desk-plane" :style="deskStyle">
        <transition name="fade">
          <span v-if="activeMachine" class="desk-halo" :style="placeOf(activeMachine)" />
        </transition>
        <span
          v-for="edge in edges"
          :key="edge.key"
          :class="[
            'desk-edge',
            {
              'desk-edge--vertical': edge.isVertical,
              'desk-edge--open': edge.isOpen && hasEdges,
            },
          ]"
          :style="{ '--x': edge.x, '--y': edge.y }" />
        <transition-group name="fade">
          <component
            :is="isCompact ? 'span' : 'button'"
            v-for="machine in machines"
            :key="machine.key"
            :aria-current="machine.key === active || undefined"
            :class="['desk-machine', { 'desk-machine--free': !!machine.target }]"
            :disabled="isCompact ? undefined : !machine.target"
            :style="placeOf(machine)"
            :type="isCompact ? undefined : 'button'"
            @click="choose(machine)">
            <scene-screen
              class="desk-screen"
              :data-background-focus="machine.key === active || undefined"
              :is-lit="machine.key === active"
              :is-offline="!machine.isOnline">
              <span v-if="!isCompact" class="desk-label">
                <span class="desk-name">{{ machine.name }}</span>
                <span class="desk-detail">{{ machine.detail }}</span>
              </span>
              <h-icon v-if="machine.os && !isCompact" class="desk-os" :size="20">
                <component :is="osIcon(machine.os)" />
              </h-icon>
            </scene-screen>
          </component>
        </transition-group>
        <transition name="fade">
          <span v-if="activeMachine" class="desk-trail" :style="placeOf(activeMachine)">
            <span class="desk-spark desk-spark--last" />
            <span class="desk-spark desk-spark--middle" />
            <span class="desk-spark" />
            <scene-cursor class="desk-cursor" :size="isCompact ? 13 : 28" />
          </span>
        </transition>
      </div>
    </div>
  </scene-stage>
</template>

<style lang="scss" scoped>
$travel: 0.55s cubic-bezier(0.3, 0.75, 0.25, 1);

.desk {
  --gap: 5px;
  --widest: 236px;

  display: flex;
}

.desk--compact {
  --gap: 2px;
  --widest: 60px;
}

.desk-room {
  flex: 1;
  margin: 18px;
  container-type: size;
}

.desk--compact .desk-room {
  margin: 8px;
}

// Une case : la plus grande qui tienne dans la scène, au format 16:10
.desk-plane {
  --width: min(100cqw / var(--columns), 100cqh / var(--rows) * 1.6, var(--widest));
  --height: calc(var(--width) / 1.6);

  position: absolute;
  top: 50%;
  left: 50%;
  width: calc(var(--width) * var(--columns));
  height: calc(var(--height) * var(--rows));
  transform: translate(-50%, -50%);
}

.desk-machine,
.desk-halo,
.desk-trail,
.desk-edge {
  position: absolute;
  top: 0;
  left: 0;
  transform: translate(calc(var(--x) * var(--width)), calc(var(--y) * var(--height)));
}

.desk-machine {
  width: var(--width);
  height: var(--height);
  padding: var(--gap);
  border: 0;
  background: none;
  font: inherit;
  text-align: left;
  container-type: size;
  outline: none;
}

.desk-screen {
  width: 100%;
  height: 100%;
  transition: transform 0.2s ease;
}

.desk--compact .desk-screen {
  border-radius: 4px;
}

.desk-machine--free {
  cursor: pointer;

  &:hover .desk-screen,
  &:focus-visible .desk-screen {
    transform: scale(1.025);
  }

  &:hover .desk-screen::after,
  &:focus-visible .desk-screen::after {
    opacity: 1;
  }

  &:focus-visible .desk-screen {
    outline: 2px solid v-bind("colors.accent");
    outline-offset: 2px;
  }
}

.desk-label {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 12px 14px;
  font-size: 13px;
}

.desk-name {
  overflow: hidden;
  font-size: 15px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.desk-detail {
  overflow: hidden;
  opacity: 0.78;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.desk-os {
  position: absolute;
  bottom: 12px;
  left: 14px;
  opacity: 0.6;
}

@container (max-width: 130px) {
  .desk-os {
    display: none;
  }

  .desk-label {
    padding: 8px 9px;
  }

  .desk-name {
    font-size: 12px;
  }

  .desk-detail {
    display: none;
  }
}

.desk-halo {
  width: var(--width);
  height: var(--height);
  transition:
    transform $travel,
    opacity 0.2s ease;

  &::before {
    content: "";
    position: absolute;
    inset: -45%;
    background: radial-gradient(closest-side, v-bind("colors.halo"), transparent);
  }
}

// Le bord commun, là où passe le curseur
.desk-edge {
  z-index: 1;
  width: calc(var(--width) * 0.42);
  height: 2px;
  margin: -1px 0 0 calc(var(--width) * -0.21);
  border-radius: 2px;
  background: v-bind("colors.accent");
  opacity: 0;
  transition: opacity 0.3s ease;
}

.desk-edge--vertical {
  width: 2px;
  height: calc(var(--height) * 0.42);
  margin: calc(var(--height) * -0.21) 0 0 -1px;
}

.desk-edge--open {
  opacity: 0.9;
}

.desk-trail {
  z-index: 2;
  width: var(--width);
  height: var(--height);
  pointer-events: none;
  transform: none;
}

// Trois points derrière le curseur : cachés sous lui à l'arrêt, ils s'étirent pendant le passage
.desk-cursor,
.desk-spark {
  position: absolute;
  top: 0;
  left: 0;
  transform: translate(
    calc((var(--x) + 0.68) * var(--width)),
    calc((var(--y) + 0.55) * var(--height))
  );
  transition: transform $travel;
}

.desk-spark {
  width: 8px;
  height: 8px;
  margin: 7px;
  border-radius: 50%;
  background: #fff;
  opacity: 0.85;
  transition-duration: 0.66s;
}

.desk-spark--middle {
  width: 6px;
  height: 6px;
  opacity: 0.6;
  transition-duration: 0.78s;
}

.desk-spark--last {
  width: 4px;
  height: 4px;
  opacity: 0.4;
  transition-duration: 0.9s;
}

.desk--compact .desk-spark {
  width: 3px;
  height: 3px;
  margin: 3px;
}

.desk--compact .desk-cursor,
.desk--compact .desk-spark {
  transform: translate(
    calc((var(--x) + 0.42) * var(--width)),
    calc((var(--y) + 0.36) * var(--height))
  );
}

@media (prefers-reduced-motion: reduce) {
  .desk-halo,
  .desk-cursor,
  .desk-spark,
  .desk-screen {
    transition: none;
  }
}
</style>
