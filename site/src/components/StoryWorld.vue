<script setup lang="ts">
import StoryDevice from "@/components/StoryDevice.vue";
import { CORAL, INK, LILAC, SUN, VIOLET, WHITE } from "@/utils/colors";
import { POINTER_PATH } from "@/utils/line/pointer";
import { FILL_COLORS, ROOM_BOTTOM } from "@/utils/story/chapters";
import type { StoryFrame } from "@/utils/story/storyEngine";

const { frame, width, height } = defineProps<{
  frame: StoryFrame;
  width: number;
  height: number;
}>();

const TYPED_LENGTH = 600;
const HILLS_PATH = "M-350 30L-262 -58L-200 6L-150 -34L-40 60V100H-350Z";
const SHORE_PATH = "M-350 56C-270 24 -180 88 -40 48V80Q-40 100 -60 100H-330Q-350 100 -350 80Z";
const MARK_PATH =
  "M32 12.5H52.5C57.47 12.5 61.5 16.53 61.5 21.5V42.5C61.5 47.47 57.47 51.5 52.5 51.5H32V48.53C31.58 48.35 31.22 48.02 31.01 47.52L21.9 24.16C21.53 23.17 22.37 22.33 23.36 22.7L32 26.07ZM11.5 12.5H29.6V15.7H11.5C8.3 15.7 5.7 18.3 5.7 21.5V42.5C5.7 45.7 8.3 48.3 11.5 48.3H29.6V51.5H11.5C6.53 51.5 2.5 47.47 2.5 42.5V21.5C2.5 16.53 6.53 12.5 11.5 12.5ZM32 48.53C32.91 48.91 34.08 48.52 34.44 47.39L37.61 38.41L46.59 35.24C48.24 34.72 48.3 32.47 46.72 31.81L32 26.07V48.53Z";
const MARK_SCREEN_PATH =
  "M32 12.5H52.5C57.47 12.5 61.5 16.53 61.5 21.5V42.5C61.5 47.47 57.47 51.5 52.5 51.5H32Z";

/** Une couleur se pose un peu à côté de la ligne, comme une impression. */
const PRINT_SHIFT = 8;

function layerStyle(opacity: number) {
  return { opacity, visibility: opacity ? undefined : ("hidden" as const) };
}
</script>

<template>
  <svg class="story-world" :viewBox="`0 0 ${width} ${height}`" aria-hidden="true">
    <defs>
      <clipPath id="story-wipe">
        <circle :cx="frame.wipe.x" :cy="frame.wipe.y" :r="frame.wipe.radius" />
      </clipPath>
      <clipPath v-for="(flood, index) in frame.floods" :id="`story-flood-${index}`" :key="index">
        <circle :cx="flood.x" :cy="flood.y" :r="flood.radius" />
      </clipPath>
    </defs>

    <rect
      v-if="frame.wipe.isRunning"
      :width="width"
      :height="height"
      :fill="frame.wipe.background"
      clip-path="url(#story-wipe)" />

    <g :transform="frame.fills[0].transform" :style="layerStyle(frame.fills[0].opacity)">
      <path
        :fill="FILL_COLORS.tangle"
        d="M-190 -20C-200 -150 -40 -170 40 -140C170 -130 230 -30 180 60C140 160 -20 170 -90 130C-170 110 -200 60 -190 -20Z" />
    </g>
    <g
      fill="none"
      :stroke="frame.ink"
      :stroke-width="frame.line.inkWidth"
      stroke-linecap="round"
      :style="layerStyle(frame.cables.opacity)">
      <path v-for="(path, index) in frame.cables.paths" :key="index" :d="path" />
    </g>

    <g :transform="frame.fills[2].transform" :style="layerStyle(frame.fills[2].opacity)">
      <g transform="translate(203 8)">
        <rect x="-350" y="-130" width="310" height="230" rx="20" :fill="VIOLET" />
        <circle cx="-92" cy="-84" r="22" :fill="SUN" />
        <path :fill="LILAC" :d="HILLS_PATH" />
        <path :fill="CORAL" :d="SHORE_PATH" />
        <rect x="-326" y="-102" width="164" height="132" rx="10" :fill="WHITE" />
      </g>
      <path
        d="M-104 -66H24M-104 -40H6M-104 -14H30M-104 12H-20"
        fill="none"
        :stroke="VIOLET"
        stroke-width="9"
        stroke-linecap="round"
        :stroke-dasharray="TYPED_LENGTH"
        :stroke-dashoffset="TYPED_LENGTH - 560 * frame.typedAmount" />
    </g>

    <g :transform="frame.fills[3].transform" :style="layerStyle(frame.fills[3].opacity)">
      <g :fill="WHITE" fill-opacity="0.4">
        <rect x="-338" y="-118" width="310" height="230" rx="20" />
        <rect x="52" y="-118" width="310" height="230" rx="20" />
      </g>
      <g clip-path="url(#story-flood-0)">
        <rect x="-350" y="-130" width="310" height="230" rx="20" :fill="VIOLET" />
        <circle cx="-110" cy="-70" r="26" :fill="SUN" />
        <path :fill="LILAC" :d="HILLS_PATH" />
        <path :fill="CORAL" :d="SHORE_PATH" />
      </g>
      <g clip-path="url(#story-flood-1)">
        <rect x="40" y="-130" width="310" height="230" rx="20" :fill="SUN" />
        <rect x="66" y="-104" width="148" height="178" rx="10" :fill="WHITE" />
        <path
          d="M88 -72H176M88 -42H190M88 -12H160M88 18H184"
          :stroke="VIOLET"
          stroke-width="9"
          stroke-linecap="round" />
        <rect x="230" y="-104" width="94" height="80" rx="10" :fill="VIOLET" />
        <rect x="230" y="-6" width="94" height="80" rx="10" :fill="CORAL" />
      </g>
    </g>

    <g :transform="frame.fills[4].transform" :style="layerStyle(frame.fills[4].opacity)">
      <path :fill="WHITE" d="M-142 -42H118C118 68 90 138 28 138H-52C-114 138 -142 68 -142 -42Z" />
      <path
        :fill="FILL_COLORS.coffee"
        d="M-142 -42H118Q118 -10 113 16C70 30 40 0 -10 14C-60 28 -90 6 -138 14Q-142 -10 -142 -42Z" />
    </g>

    <g :transform="frame.fills[5].transform" :style="layerStyle(frame.fills[5].opacity)">
      <g
        v-for="room in frame.lights"
        :key="room.left"
        :transform="`translate(${room.left + PRINT_SHIFT} ${room.top + PRINT_SHIFT})`">
        <rect
          :width="room.right - room.left"
          :height="ROOM_BOTTOM - room.top"
          rx="20"
          :fill="FILL_COLORS.darkScreen" />
        <g :opacity="room.opacity.toFixed(3)">
          <rect
            :width="room.right - room.left"
            :height="ROOM_BOTTOM - room.top"
            rx="20"
            :fill="room.color" />
          <path
            :d="`M26 34H${room.right - room.left - 68}M26 60H${room.right - room.left - 92}`"
            :stroke="room.lineColor"
            stroke-width="9"
            stroke-linecap="round"
            opacity="0.85" />
        </g>
      </g>
    </g>

    <g
      v-for="(device, index) in frame.devices"
      :key="index"
      :transform="device.transform"
      :style="layerStyle(device.opacity)">
      <story-device
        :is-mouse="device.isMouse"
        :outline="frame.deviceOutline"
        :pressed-key="index ? -1 : frame.pressedKey" />
    </g>

    <g fill="none" stroke-linejoin="round" :stroke="frame.ink">
      <path
        :d="frame.line.hair"
        :stroke-width="frame.line.hairWidth"
        :opacity="frame.line.hairOpacity" />
      <path
        :d="frame.line.ink"
        :stroke-width="frame.line.inkWidth"
        :stroke-linecap="frame.line.cap"
        :opacity="frame.line.inkOpacity" />
    </g>
    <g
      v-if="frame.wipe.isRunning"
      fill="none"
      stroke-linejoin="round"
      :stroke="frame.wipe.ink"
      clip-path="url(#story-wipe)">
      <path
        :d="frame.line.hair"
        :stroke-width="frame.line.hairWidth"
        :opacity="frame.line.hairOpacity" />
      <path
        :d="frame.line.ink"
        :stroke-width="frame.line.inkWidth"
        :stroke-linecap="frame.line.cap"
        :opacity="frame.line.inkOpacity" />
    </g>

    <g :transform="frame.mark.transform" :fill="WHITE">
      <path :d="MARK_SCREEN_PATH" :style="layerStyle(frame.mark.screenOpacity)" />
      <path :d="MARK_PATH" :style="layerStyle(frame.mark.opacity)" />
    </g>
    <path
      :d="POINTER_PATH"
      :fill="WHITE"
      :stroke="INK"
      stroke-width="1.8"
      stroke-linejoin="round"
      paint-order="stroke"
      :transform="frame.pointer.transform"
      :style="layerStyle(frame.pointer.opacity)" />
  </svg>
</template>

<style lang="scss" scoped>
.story-world {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  touch-action: pan-y;
}
</style>
