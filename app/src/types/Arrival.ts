/** Essai de la commande d'arrivée (voir `src/arrival.rs`) */
export type ArrivalTest =
  | { result: "spot"; x: number; y: number; display: string | null; ms: number }
  | { result: "unknownDisplay"; display: string }
  | { result: "timeout"; ms: number }
  /** `code` : `null` si le système a arrêté la commande */
  | { result: "noAnswer"; code: number | null }
  | { result: "unreadable"; output: string }
  | { result: "launchFailed"; error: string };
