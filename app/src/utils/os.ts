import { IconDeviceDesktop, IconDeviceLaptop } from "@tabler/icons-vue";

const OS_LABELS: Record<string, string> = { macos: "macOS", windows: "Windows", linux: "Linux" };

/** Système d'après le navigateur : connu avant la réponse de Baskul, et quand il est arrêté */
export function hostOs() {
  if (navigator.userAgent.includes("Windows")) {
    return "windows";
  }
  return navigator.userAgent.includes("Mac") ? "macos" : "linux";
}

export function osLabel(os: string) {
  return OS_LABELS[os] ?? os;
}

export function osIcon(os?: string) {
  return os === "macos" ? IconDeviceLaptop : IconDeviceDesktop;
}
