<script setup lang="ts">
import { useId } from "vue";
import { MARK_DEEP, MARK_LIGHT } from "@/utils/naiveTheme";

const { size = 96, isMoving = false } = defineProps<{
  size?: number;
  /** Le curseur va et vient d'un écran à l'autre */
  isMoving?: boolean;
}>();

const id = useId();
const CURSOR =
  "M1.5.4 19.2 7.3C20.4 7.8 20.35 9.5 19.1 9.9L12.3 12.3 9.9 19.1C9.5 20.35 7.8 20.4 7.3 19.2L.4 1.5C.12.75.75.12 1.5.4Z";
</script>

<template>
  <svg
    aria-hidden="true"
    :class="['brand-mark', { 'brand-mark--moving': isMoving }]"
    :height="size"
    viewBox="0 0 64 64"
    :width="size">
    <defs>
      <linearGradient
        :id="`${id}-ink`"
        gradientUnits="userSpaceOnUse"
        x1="4"
        x2="60"
        y1="10"
        y2="54">
        <stop offset="0" :stop-color="MARK_LIGHT" />
        <stop offset="1" :stop-color="MARK_DEEP" />
      </linearGradient>
      <!-- Le curseur est plein à gauche du bord, évidé à droite -->
      <mask :id="`${id}-left`" height="64" maskUnits="userSpaceOnUse" width="64" x="0" y="0">
        <path
          d="M29.6 12.5H11.5a9 9 0 0 0-9 9v21a9 9 0 0 0 9 9H29.6v-3.2H11.5a5.8 5.8 0 0 1-5.8-5.8v-21a5.8 5.8 0 0 1 5.8-5.8H29.6Z"
          fill="#fff" />
        <g class="brand-mark-cursor"><path :d="CURSOR" fill="#fff" /></g>
        <path d="M32 0H64V64H32Z" fill="#000" />
      </mask>
      <mask :id="`${id}-right`" height="64" maskUnits="userSpaceOnUse" width="64" x="0" y="0">
        <path d="M32 12.5H52.5a9 9 0 0 1 9 9v21a9 9 0 0 1-9 9H32Z" fill="#fff" />
        <g class="brand-mark-cursor"><path :d="CURSOR" fill="#000" /></g>
      </mask>
    </defs>
    <path :d="'M0 0H64V64H0Z'" :fill="`url(#${id}-ink)`" :mask="`url(#${id}-left)`" />
    <path :d="'M0 0H64V64H0Z'" :fill="`url(#${id}-ink)`" :mask="`url(#${id}-right)`" />
  </svg>
</template>

<style lang="scss" scoped>
.brand-mark-cursor {
  transform: translate(21.4px, 22.2px) scale(1.32);
}

.brand-mark--moving .brand-mark-cursor {
  animation: brand-mark-cross 2.6s cubic-bezier(0.5, 0, 0.2, 1) infinite;
}

@keyframes brand-mark-cross {
  0%,
  8% {
    transform: translate(9px, 21px) scale(0.9);
  }

  46%,
  58% {
    transform: translate(38px, 24px) scale(0.9);
  }

  96%,
  100% {
    transform: translate(9px, 21px) scale(0.9);
  }
}

@media (prefers-reduced-motion: reduce) {
  .brand-mark--moving .brand-mark-cursor {
    animation: none;
  }
}
</style>
