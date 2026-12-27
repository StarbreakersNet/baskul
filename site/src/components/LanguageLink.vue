<script setup lang="ts">
import { useSite } from "@/composables/useSite";
import { rememberLanguage } from "@/utils/language";
import { otherLocale, urlOf } from "@/utils/locale";

const { locale } = useSite();
const target = otherLocale(locale);
</script>

<template>
  <a :href="urlOf(target)" :hreflang="target" :lang="target" @click="rememberLanguage(target)">
    <slot />
  </a>
</template>
