const MINUTE_MS = 60_000;
const HOUR_MIN = 60;
const DAY_MIN = 24 * HOUR_MIN;

/** "42 min", "3 h 05" ; `null` à partir d'un jour, où une date est plus parlante */
export function shortDuration(ms: number) {
  const minutes = Math.max(0, Math.floor(ms / MINUTE_MS));
  if (minutes >= DAY_MIN) {
    return null;
  }
  return minutes < HOUR_MIN
    ? `${minutes} min`
    : `${Math.floor(minutes / HOUR_MIN)} h ${String(minutes % HOUR_MIN).padStart(2, "0")}`;
}
