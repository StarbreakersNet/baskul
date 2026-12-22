import type { Component } from "vue";
import {
  IconPlayerPlay,
  IconPlayerTrackNext,
  IconPlayerTrackPrev,
  IconVolume,
  IconVolume2,
  IconVolume3,
} from "@tabler/icons-vue";

export interface DrawnKey {
  id: string;
  label: string;
  /** Largeur, une touche ordinaire = 1 */
  width?: number;
  icon?: Component;
  kind?: "media" | "iso";
}

function plain(prefix: string, count: number): DrawnKey[] {
  return Array.from({ length: count }, (_, index) => ({ id: `${prefix}${index}`, label: "" }));
}

function media(id: string, icon: Component): DrawnKey {
  return { id, label: "", icon, kind: "media" };
}

/** Clavier européen (ISO) dessiné dans les réglages, sans légendes : seules les touches en cause en ont */
export const KEYBOARD_ROWS: DrawnKey[][] = [
  [
    ...plain("f", 7),
    media("previous", IconPlayerTrackPrev),
    media("play", IconPlayerPlay),
    media("next", IconPlayerTrackNext),
    media("mute", IconVolume3),
    media("down", IconVolume2),
    media("up", IconVolume),
  ],
  [
    { id: "section", label: "²", kind: "iso" },
    ...plain("n", 12),
    { id: "back", label: "", width: 1.8 },
  ],
  [{ id: "tab", label: "", width: 1.5 }, ...plain("a", 12), { id: "enter", label: "", width: 1.3 }],
  [{ id: "caps", label: "", width: 1.8 }, ...plain("q", 12), { id: "enter2", label: "" }],
  [
    { id: "shift", label: "", width: 1.3 },
    { id: "angle", label: "<", kind: "iso" },
    ...plain("w", 10),
    { id: "shift2", label: "", width: 2.5 },
  ],
  [
    { id: "ctrl", label: "", width: 1.4 },
    { id: "win", label: "", width: 1.2 },
    { id: "alt", label: "", width: 1.2 },
    { id: "space", label: "", width: 6 },
    { id: "altgr", label: "", width: 1.2 },
    { id: "menu", label: "", width: 1.2 },
    { id: "ctrl2", label: "", width: 1.4 },
  ],
];
