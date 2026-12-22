import { createRouter, createWebHashHistory } from "vue-router";
import AdvancedSection from "@/components/settings/AdvancedSection.vue";
import ClipboardSection from "@/components/settings/ClipboardSection.vue";
import InterfaceSection from "@/components/settings/InterfaceSection.vue";
import KeyboardSection from "@/components/settings/KeyboardSection.vue";
import MachineSection from "@/components/settings/MachineSection.vue";
import MouseSection from "@/components/settings/MouseSection.vue";
import SwitchingSection from "@/components/settings/SwitchingSection.vue";
import AboutView from "@/views/AboutView.vue";
import HomeView from "@/views/HomeView.vue";
import LogView from "@/views/LogView.vue";
import SettingsView from "@/views/SettingsView.vue";
import type { Role } from "@/types/Config";

declare module "vue-router" {
  interface RouteMeta {
    /** Clé de traduction du titre de la page */
    title: string;
    /** La page a besoin que Baskul réponde */
    needsDaemon: boolean;
    /** Réglages propres à ce rôle */
    role?: Role;
    /** La page tient dans la fenêtre : elle ne défile pas, son contenu si */
    isFilled?: boolean;
  }
}

// Historique "hash" : Tauri sert les pages sans serveur
export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/",
      name: "home",
      component: HomeView,
      meta: { title: "nav.home", needsDaemon: true },
    },
    {
      path: "/reglages",
      name: "settings",
      component: SettingsView,
      redirect: { name: "settings-machine" },
      children: [
        {
          path: "machine",
          name: "settings-machine",
          component: MachineSection,
          meta: { title: "nav.machine", needsDaemon: true },
        },
        {
          path: "ecrans",
          name: "settings-switching",
          component: SwitchingSection,
          meta: { title: "nav.switching", needsDaemon: true, role: "primary" },
        },
        {
          path: "souris",
          name: "settings-mouse",
          component: MouseSection,
          meta: { title: "nav.mouse", needsDaemon: true, role: "secondary" },
        },
        {
          path: "clavier",
          name: "settings-keyboard",
          component: KeyboardSection,
          meta: { title: "nav.keyboard", needsDaemon: true },
        },
        {
          path: "presse-papiers",
          name: "settings-clipboard",
          component: ClipboardSection,
          meta: { title: "nav.clipboard", needsDaemon: true },
        },
        {
          path: "interface",
          name: "settings-interface",
          component: InterfaceSection,
          meta: { title: "nav.interface", needsDaemon: true },
        },
        {
          path: "avance",
          name: "settings-advanced",
          component: AdvancedSection,
          meta: { title: "nav.advanced", needsDaemon: true },
        },
      ],
    },
    {
      path: "/journal",
      name: "log",
      component: LogView,
      meta: { title: "nav.log", needsDaemon: true, isFilled: true },
    },
    {
      path: "/a-propos",
      name: "about",
      component: AboutView,
      meta: { title: "nav.about", needsDaemon: false },
    },
    { path: "/:rest(.*)*", redirect: { name: "home" } },
  ],
});
