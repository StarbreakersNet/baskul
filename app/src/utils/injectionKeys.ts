import type { InjectionKey, Ref } from "vue";
import type { Role } from "@/types/Config";
import type { PanelStyle } from "@/utils/panelStyle";

/** Rôle choisi pour cette machine : les réglages de l'autre rôle sont masqués */
export const ROLE_KEY: InjectionKey<Readonly<Ref<Role>>> = Symbol("role");
/** Système de cette machine : "macos", "windows" ou "linux" */
export const OS_KEY: InjectionKey<Readonly<Ref<string>>> = Symbol("os");
/** Matière des panneaux : opaques, ou en verre dépoli devant le fond animé */
export const PANEL_KEY: InjectionKey<Readonly<Ref<PanelStyle>>> = Symbol("panel");
