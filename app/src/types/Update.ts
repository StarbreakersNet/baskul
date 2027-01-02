/** Voir `core/src/version.rs` */
export type UpdateChannel = "stable" | "beta" | "alpha";

/** Voir `src/update.rs` */
export type UpdateState =
  | { state: "idle" | "checking" | "upToDate" }
  | { state: "available"; version: string; notes: string; url: string }
  | { state: "downloading"; version: string; done: number; total: number }
  | { state: "ready"; version: string; notes: string; url: string }
  | { state: "installing"; version: string }
  | { state: "error"; message: string };

export type MachineStep =
  | { step: "preparing"; done: number; total: number }
  | { step: "ready" | "installing" | "updated" | "manual" }
  | { step: "failed"; message: string };

export type MachineUpdate = MachineStep & { name: string };

/** Mise à jour de toutes les machines : voir `src/update_all.rs` */
export interface UpdateAllInfo {
  available: boolean;
  /** Machines plus anciennes que les autres */
  outdated: string[];
  phase: "idle" | "preparing" | "installing" | "finished" | "failed";
  version: string | null;
  error: string | null;
  machines: MachineUpdate[];
}

export type UpdateInfo = UpdateState & {
  current: string;
  channel: UpdateChannel;
  checkedAt: number | null;
  /** Installation automatique possible sur ce système */
  canInstall: boolean;
  /** Dernière version du canal, quand celle installée vient d'un canal moins stable */
  goBackVersion: string | null;
  /** Page des versions publiées */
  releases: string;
};
