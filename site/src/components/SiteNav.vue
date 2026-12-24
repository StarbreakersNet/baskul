<script setup lang="ts">
import BrandLogo from "@/components/BrandLogo.vue";
import { useSite } from "@/composables/useSite";
import { otherLocale, urlOf } from "@/utils/locale";

const { locale, text } = useSite();
const target = otherLocale(locale);
</script>

<template>
  <header class="site-nav">
    <brand-logo />
    <nav class="site-nav-links" :aria-label="text.nav.label">
      <a class="site-nav-wide" href="#pairing">{{ text.nav.pairing }}</a>
      <a class="site-nav-wide" href="#placement">{{ text.nav.placement }}</a>
      <a class="site-nav-wide" href="#clipboard">{{ text.nav.clipboard }}</a>
      <a class="site-nav-wide" href="#encryption">{{ text.nav.encryption }}</a>
      <a href="#download">{{ text.nav.download }}</a>
      <a :href="urlOf(target)" :hreflang="target" :lang="target">{{ text.nav.language }}</a>
    </nav>
  </header>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.site-nav {
  @include mixins.page;

  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  padding-block: 22px;
}

.site-nav-links {
  display: flex;
  gap: 28px;

  a {
    @include mixins.menu-link;

    padding-block: 10px;
    font-weight: 500;
  }
}

@media (max-width: variables.$narrow) {
  .site-nav-links {
    gap: 20px;
  }

  .site-nav-wide {
    display: none;
  }
}
</style>
