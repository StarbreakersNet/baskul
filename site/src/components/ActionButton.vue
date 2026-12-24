<script setup lang="ts">
import { ref } from "vue";

const {
  href,
  tone = "violet",
  size = "large",
} = defineProps<{
  /** Un lien s'il est donné, sinon un bouton */
  href?: string;
  tone?: "violet" | "outline" | "paper" | "coral";
  size?: "small" | "large";
}>();

/** -1 à gauche, 1 à droite : le bouton penche du côté où arrive le pointeur */
const lean = ref(0);

function leanTo(event: PointerEvent) {
  const { left, width } = (event.currentTarget as HTMLElement).getBoundingClientRect();
  lean.value = event.clientX < left + width / 2 ? -1 : 1;
}
</script>

<template>
  <component
    :is="href ? 'a' : 'button'"
    class="action-button"
    :class="[`action-button--${tone}`, `action-button--${size}`]"
    :style="{ '--lean': lean }"
    :href="href"
    :type="href ? undefined : 'button'"
    @pointerenter="leanTo($event)">
    <slot />
  </component>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.action-button {
  --button: #{variables.$violet};
  --button-text: #fff;
  --button-hover: #{variables.$deep};
  --button-hover-text: #fff;

  position: relative;
  isolation: isolate;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border: 0;
  background: var(--button);
  color: var(--button-text);
  font-weight: 650;
  text-decoration: none;
  transition:
    transform 0.5s cubic-bezier(0.3, 1.7, 0.5, 1),
    color 0.25s;

  &::before {
    content: "";
    position: absolute;
    inset: -1px;
    z-index: -1;
    background: var(--button-hover);
    opacity: 0;
    transition: opacity 0.3s;
  }
}

.action-button--large {
  min-height: 54px;
  padding: 0 26px;
  border-radius: 18px;
}

.action-button--small {
  min-height: 46px;
  padding: 0 17px;
  border-radius: 14px;
  font-size: 16px;
}

.action-button--outline {
  --button: transparent;
  --button-text: inherit;
  --button-hover: #{variables.$ink};

  box-shadow: inset 0 0 0 2.5px currentcolor;
}

.action-button--paper {
  --button: #fff;
  --button-text: #{variables.$ink};
}

.action-button--coral {
  --button: #{variables.$coral};
  --button-text: #{variables.$ink};
  --button-hover: #{variables.$sun};
  --button-hover-text: #{variables.$ink};
}

// Un appui sur un écran tactile laisserait le bouton allumé
@media (hover: hover) {
  .action-button:hover {
    color: var(--button-hover-text);
    transform: translateY(3px) rotate(calc(var(--lean) * 1.4deg));

    &::before {
      opacity: 1;
    }
  }
}

.action-button:active {
  transform: translateY(5px);
}
</style>
