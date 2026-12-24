<script setup lang="ts">
import { useTemplateRef } from "vue";
import ActionButton from "@/components/ActionButton.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import { useFirstView } from "@/composables/useFirstView";
import { useSite } from "@/composables/useSite";
import { MIROAR_URL } from "@/utils/links";

const { text } = useSite();

const viewRef = useTemplateRef("viewRef");
const isSeen = useFirstView(viewRef, 0.4);
</script>

<template>
  <feature-section id="miroar" class="miroar-nod" thread-side="right">
    <div class="miroar-nod-columns">
      <svg
        ref="viewRef"
        class="miroar-nod-view"
        :class="{ 'miroar-nod-view--seen': isSeen }"
        viewBox="0 0 640 430"
        role="img"
        :aria-label="text.miroar.drawing">
        <defs>
          <linearGradient id="miroar-sun" x2="0" y2="1">
            <stop stop-color="#ffe3f1" />
            <stop offset="1" stop-color="#e07af0" />
          </linearGradient>
          <clipPath id="miroar-sky"><path d="M60 40h520v196H60z" /></clipPath>
        </defs>
        <rect x="72" y="52" width="520" height="330" rx="28" fill="#6d2170" />
        <g clip-path="url(#miroar-sky)">
          <circle class="miroar-nod-sun" cx="332" cy="242" r="98" fill="url(#miroar-sun)" />
        </g>
        <path
          class="miroar-nod-line"
          pathLength="1"
          d="M-20 236H60V68Q60 40 88 40H552Q580 40 580 68V342Q580 370 552 370H88Q60 370 60 342V236H222C222 90 418 90 418 236H580H222C214 236 214 268 236 268H404C424 268 424 300 400 300H268C250 300 250 332 272 332H366" />
      </svg>
      <div class="miroar-nod-text">
        <h2>{{ text.miroar.title }}</h2>
        <p v-for="paragraph in text.miroar.paragraphs" :key="paragraph">{{ paragraph }}</p>
        <action-button class="miroar-nod-button" tone="coral" :href="MIROAR_URL">
          {{ text.miroar.button }}
        </action-button>
      </div>
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.miroar-nod {
  padding-block: clamp(90px, 14vh, 140px);
  background: variables.$dusk;
  color: #fff;
}

.miroar-nod-columns {
  @include mixins.columns(7fr, 5fr);
}

.miroar-nod-view {
  @include mixins.drawing;
}

.miroar-nod-line {
  @include mixins.self-drawing(3.2s);

  stroke: #f9a8d4;
  stroke-width: 9;
}

.miroar-nod-sun {
  opacity: 0;
  transform: translateY(46px);
  transition:
    opacity 1s 1.3s,
    transform 1.8s 1.1s cubic-bezier(0.2, 0.8, 0.3, 1);
}

.miroar-nod-view--seen {
  .miroar-nod-line {
    stroke-dashoffset: 0;
  }

  .miroar-nod-sun {
    opacity: 1;
    transform: none;
  }
}

.miroar-nod-text p {
  margin-top: 18px;
}

.miroar-nod-button {
  margin-top: 24px;
}

@media (max-width: variables.$narrow) {
  .miroar-nod-view {
    order: 2;
  }
}
</style>
