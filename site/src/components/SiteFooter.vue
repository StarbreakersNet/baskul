<script setup lang="ts">
import BrandLogo from "@/components/BrandLogo.vue";
import { useSite } from "@/composables/useSite";
import { GUIDE_URL, MIROAR_URL, RELEASES_URL, REPOSITORY_URL } from "@/utils/links";
import { otherLocale, urlOf } from "@/utils/locale";

const { locale, text } = useSite();
const target = otherLocale(locale);
</script>

<template>
  <footer class="site-footer">
    <div class="site-footer-content">
      <brand-logo class="site-footer-logo" />
      <a :href="GUIDE_URL">{{ text.footer.guide }}</a>
      <a :href="RELEASES_URL">{{ text.footer.releases }}</a>
      <a :href="REPOSITORY_URL">{{ text.footer.code }}</a>
      <a :href="MIROAR_URL">Miroar</a>
      <a :href="urlOf(target)" :hreflang="target" :lang="target">{{ text.nav.language }}</a>
    </div>
  </footer>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.site-footer {
  position: relative;
  padding-block: 44px;
  background: variables.$deep;
  color: #fff;
  font-weight: 600;
}

.site-footer-content {
  @include mixins.page;

  display: flex;
  flex-wrap: wrap;
  gap: 12px 28px;
  align-items: center;

  a {
    @include mixins.menu-link;

    padding-block: 8px;
  }
}

.site-footer-logo {
  height: 36px;
  margin-right: auto;
}
</style>
