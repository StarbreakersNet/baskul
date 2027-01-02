// Faux Baskul pour `yarn dev:mock` : le front tourne seul dans un navigateur, sans Tauri ni Rust.
// Chargé par main.ts dans ce mode seulement, jamais dans le build. État choisi dans l'adresse :
// ?state=connected|waiting|error|offline&role=primary|secondary&os=windows|macos|linux&welcome
// &buttons=close,minimize,maximize: (boutons de fenêtre du bureau, sous Linux)
// &update=ready|outdated|failed|goback
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type { InvokeArgs } from "@tauri-apps/api/core";
import en from "@locales/en.json";
import fr from "@locales/fr.json";
import type { ActivityEvent } from "@/types/Activity";
import type { ArrivalTest } from "@/types/Arrival";
import type { BaskulConfig, Role } from "@/types/Config";
import type { CommandError, DaemonInfo, DaemonStatus, LogTail, Peer } from "@/types/Daemon";
import type { CaptureState } from "@/types/Hotkey";
import type { LatencyInfo } from "@/types/Latency";
import type { NetworkInfo } from "@/types/Network";
import type { PairingState } from "@/types/Pairing";
import type { ProfilesInfo } from "@/types/Profiles";
import type { MachineUpdate, UpdateAllInfo, UpdateInfo, UpdateState } from "@/types/Update";
import { i18n } from "@/utils/locale";

type Scenario = "connected" | "waiting" | "error" | "offline";

interface MockState {
  scenario: Scenario;
  config: BaskulConfig;
  started: number;
  activePeer: string | null;
  captureStartedAt: number | null;
  pairingStartedAt: number | null;
  profiles: Record<string, BaskulConfig>;
  activity: ActivityEvent[];
  activityVersion: number;
  updateAllStartedAt: number | null;
  goBackStartedAt: number | null;
}

const VERSION = "0.10.0";
const HOSTNAME = "atelier";
const ADDRESS = "192.168.1.20";
const PORT = 24800;
const CAPTURE_MS = 1500;
const START_MS = 1200;
const PAIRING_MS = 4000;
const INSTALL_MS = 4000;
const NEW_VERSION = "0.11.0";
const BETA_VERSION = "0.11.0-beta.2";
const DOWNLOAD_MS = 5000;
const DOWNLOAD_SIZE = 9_000_000;

// Comme Tauri, qui sérialise les arguments en JSON : la config arrive en objet réactif de Vue
function copyAsJson<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function param(name: string) {
  return new URLSearchParams(window.location.search).get(name);
}

function scenarioFromUrl(): Scenario {
  const value = param("state");
  return value === "waiting" || value === "error" || value === "offline" ? value : "connected";
}

// Par défaut une principale Windows et une pilotée Mac, le cas le plus courant
function osFromUrl(role: Role) {
  return param("os") ?? (role === "primary" ? "windows" : "macos");
}

function defaultConfig(role: Role): BaskulConfig {
  return {
    role,
    name: "",
    network: {
      connect: "",
      listen: `0.0.0.0:${PORT}`,
      interface: "",
      discovery: true,
      secret: "abcd-efgh-jkmn-pqrs",
    },
    screen: {
      edge_switching: true,
      secondary_position: "right",
      corner_size: 10,
      pause_edges_for: [],
    },
    layout: {
      machines: [
        { name: "macbook", x: 1, y: 0 },
        { name: "pc-salon", x: 2, y: 0 },
      ],
    },
    mouse: { speed: 1 },
    scroll: {
      mode: "lines",
      lines_per_notch: 3,
      pixels_per_notch: 40,
      smooth_speed: "medium",
      smoothness: "regular",
      smooth_precision: false,
      trackpad_simulation: false,
      invert_vertical: false,
      invert_horizontal: false,
    },
    buttons: { side_buttons: "buttons" },
    keyboard: { iso_swap: "auto", media_keys: "cursor", remap: {} },
    clipboard: {
      enabled: true,
      images: true,
      html: true,
      files: false,
      max_size_mb: 20,
      max_files_mb: 100,
      skip_sensitive: true,
    },
    activity: { mirror: true, programs: [] },
    arrival: { command: "", hide_bubble: false },
    hotkeys: {
      switch_to_secondary: "Shift+F12",
      return_to_primary: "Shift+F11",
      next_machine: "",
      toggle_lock: "",
    },
    ui: {
      theme: "system",
      language: "system",
      tray_icon: "color",
      arrival_bubble: true,
      notifications: false,
      background: "current",
    },
    updates: { check: true },
    log: { level: "info" },
  };
}

// Textes que Baskul envoie lui-même, dans la langue de la fenêtre (section "daemon" des traductions)
function daemonText(key: keyof typeof fr.daemon.status, params: Record<string, string> = {}) {
  const messages = i18n.global.locale.value === "fr" ? fr.daemon.status : en.daemon.status;
  return Object.entries(params).reduce(
    (text, [name, value]) => text.replace(`{${name}}`, value),
    messages[key]
  );
}

function peers(state: MockState): Peer[] {
  const now = Date.now();
  return state.config.role === "primary"
    ? [
        { name: "macbook", os: "macos", since: now - 42 * 60_000 },
        { name: "pc-salon", os: "windows", since: now - 5 * 60_000 },
      ]
    : [{ name: "bureau", os: "windows", since: now - 18 * 60_000 }];
}

function waitingText(state: MockState) {
  return state.config.role === "primary"
    ? daemonText("waitingClients", { address: state.config.network.listen })
    : daemonText("searching");
}

function connectionOf(state: MockState) {
  const connected = state.scenario === "connected" ? peers(state) : [];
  if (state.scenario === "error") {
    const detail = daemonText("wrongSecret");
    return {
      state: "error" as const,
      detail,
      summary: daemonText("error", { error: detail }),
      connected,
    };
  }
  if (state.scenario === "waiting") {
    const detail = waitingText(state);
    return { state: "waiting" as const, detail, summary: detail, connected };
  }
  const names = connected.map(peer => peer.name).join(", ");
  return {
    state: "connected" as const,
    detail: "",
    summary: daemonText("connected", { peer: names }),
    connected,
  };
}

function installedVersion() {
  return param("update") === "goback" ? BETA_VERSION : VERSION;
}

function updateState(state: MockState): UpdateState {
  if (param("update") === "ready" || param("update") === "failed") {
    return { state: "ready", version: NEW_VERSION, notes: "", url: "" };
  }
  if (state.goBackStartedAt) {
    const done = (Date.now() - state.goBackStartedAt) / DOWNLOAD_MS;
    return done < 1
      ? { state: "downloading", version: VERSION, done: done * DOWNLOAD_SIZE, total: DOWNLOAD_SIZE }
      : { state: "installing", version: VERSION };
  }
  return { state: "upToDate" };
}

function updateInfo(state: MockState): UpdateInfo {
  return {
    ...updateState(state),
    current: installedVersion(),
    channel: "stable",
    checkedAt: Date.now() - 3_600_000,
    canInstall: true,
    goBackVersion: installedVersion() === BETA_VERSION ? VERSION : null,
    releases: "https://github.com/StarbreakersNet/baskul/releases",
  };
}

function machineUpdate(name: string, index: number, elapsed: number): MachineUpdate {
  const done = Math.min(1, elapsed / (DOWNLOAD_MS * (index + 1)));
  if (param("update") === "failed" && index === 1 && done === 1) {
    return { name, step: "failed", message: "GitHub injoignable" };
  }
  return done < 1
    ? { name, step: "preparing", done: done * DOWNLOAD_SIZE, total: DOWNLOAD_SIZE }
    : { name, step: "ready" };
}

/** Une fois tout téléchargé, les machines s'installent l'une après l'autre */
function installSteps(machines: MachineUpdate[], elapsed: number): MachineUpdate[] {
  const installing = elapsed - DOWNLOAD_MS * machines.length;
  const areAllReady = machines.every(machine => machine.step === "ready");
  return areAllReady && installing > 0
    ? machines.map(({ name }, index) => ({
        name,
        step: installing > INSTALL_MS * (index + 1) ? "updated" : "installing",
      }))
    : machines;
}

function updateAllInfo(state: MockState): UpdateAllInfo {
  const isPrimary = state.config.role === "primary";
  const peers = connectionOf(state).connected.map(peer => peer.name);
  const hasPeers = peers.length > 0;
  const names = isPrimary ? peers : [state.config.name || HOSTNAME, "Salon"];
  const outdated = hasPeers && param("update") === "outdated" ? names.slice(0, 1) : [];
  const elapsed = Date.now() - (state.updateAllStartedAt ?? Date.now());
  const machines = state.updateAllStartedAt
    ? installSteps(
        names.map((name, index) => machineUpdate(name, index, elapsed)),
        elapsed
      )
    : [];
  const failed = machines.find(machine => machine.step === "failed");
  let phase: UpdateAllInfo["phase"] = "idle";
  if (machines.length) {
    phase = machines.some(machine => machine.step === "preparing") ? "preparing" : "installing";
  }
  return {
    available:
      hasPeers &&
      (phase === "idle" || !!failed) &&
      (outdated.length > 0 || updateInfo(state).state === "ready"),
    outdated,
    phase: failed ? "failed" : phase,
    version: NEW_VERSION,
    error: failed ? `échec sur ${failed.name} : la mise à jour a été arrêtée` : null,
    machines,
  };
}

function updateAction(state: MockState, action: unknown) {
  if (action === "installAll") {
    state.updateAllStartedAt = Date.now();
  }
  if (action === "goBack") {
    state.goBackStartedAt = Date.now();
  }
  return action === "installAll" ? updateAllInfo(state) : updateInfo(state);
}

function offlineError(): CommandError {
  return { kind: "offline", message: "Baskul ne répond pas (faux backend : ?state=offline)" };
}

function status(state: MockState): DaemonStatus {
  if (state.scenario === "offline") {
    throw offlineError();
  }
  const connection = connectionOf(state);
  return {
    state: connection.state,
    detail: connection.detail,
    summary: connection.summary,
    remote_active: state.activePeer !== null,
    locked: false,
    warning: null,
    peers: connection.connected,
    active_peer: connection.connected.length ? state.activePeer : null,
    name: state.config.name || HOSTNAME,
    role: state.config.role,
    version: installedVersion(),
    started: state.started,
    update: updateInfo(state),
    update_all: updateAllInfo(state),
    activity: state.activityVersion,
    edges_paused_by: null,
    foreground: "firefox",
  };
}

function info(state: MockState): DaemonInfo {
  return {
    config: copyAsJson(state.config),
    error: null,
    path: "/home/moi/.config/baskul/config.toml",
    os: osFromUrl(state.config.role),
    hostname: HOSTNAME,
    address: ADDRESS,
    version: installedVersion(),
    exe: "/usr/bin/baskul",
  };
}

const LOG_SAMPLE: [string, string][] = [
  ["INFO ", "[baskul] Baskul 0.10.0 démarre en machine principale"],
  ["INFO ", "[baskul::net] écoute sur 0.0.0.0:24800, annonce Bonjour active"],
  ["DEBUG", "[baskul::discovery] service _baskul._tcp publié sur Ethernet (192.168.1.20)"],
  ["INFO ", "[baskul::net] macbook (macos) connectée depuis 192.168.1.31"],
  ["DEBUG", "[baskul::clipboard] texte mis en forme envoyé à macbook (1,2 Ko)"],
  ["INFO ", "[baskul::primary] clavier et souris sur macbook (bord droit)"],
  ["INFO ", "[baskul::net] pc-salon (windows) connectée depuis 192.168.1.44"],
  ["WARN ", "[baskul::net] pc-salon : aller-retour de 38 ms, au-delà de 30 ms"],
  ["INFO ", "[baskul::primary] retour sur cette machine (Shift+F11)"],
  ["DEBUG", "[baskul::clipboard] image PNG reçue de macbook (412 Ko)"],
  ["ERROR", "[baskul::net] pc-salon : connexion perdue, nouvelle tentative"],
  ["INFO ", "[baskul::net] pc-salon : connexion rétablie en 2 s"],
];
const LOG_LINES = LOG_SAMPLE.concat(...Array.from({ length: 6 }, () => LOG_SAMPLE.slice(4)));
const LOG_END = Date.now();

function logTail(): LogTail {
  const text = LOG_LINES.map(([level, line], index) => {
    const time = new Date(LOG_END - (LOG_LINES.length - index) * 47_000);
    return `${time.toISOString().replace("T", " ").slice(0, 23)} ${level} ${line}`;
  }).join("\n");
  return { path: "/home/moi/.local/state/baskul/baskul.log", text };
}

function network(): NetworkInfo {
  return {
    interfaces: [
      { name: "eth0", label: "Ethernet", addresses: [ADDRESS] },
      { name: "wlan0", label: "Wi-Fi", addresses: ["192.168.1.34"] },
    ],
    primaries: [{ name: "bureau", addresses: ["192.168.1.10"], os: "windows", protocol: 3 }],
    protocol: 3,
    defaultPort: PORT,
  };
}

function capture(state: MockState, action: unknown): CaptureState | null {
  if (action === "start") {
    state.captureStartedAt = Date.now();
  }
  if (action === "cancel") {
    state.captureStartedAt = null;
  }
  const isDone =
    state.captureStartedAt !== null && Date.now() - state.captureStartedAt > CAPTURE_MS;
  return action === "poll"
    ? isDone
      ? { state: "done", hotkey: "Ctrl+Alt+K" }
      : { state: "waiting" }
    : null;
}

function switchTo(state: MockState, to: unknown) {
  const isPrimary = state.config.role === "primary";
  const target = peers(state).find(peer => peer.name === to)?.name ?? null;
  // Sur une pilotée, `activePeer` indique seulement que le clavier et la souris agissent ici
  state.activePeer = isPrimary ? target : target ? null : HOSTNAME;
  return null;
}

// "echo 0.25,0.6" répond ce point ; toute autre commande n'en donne pas
function testArrivalCommand(command: unknown): ArrivalTest {
  const answer = /^echo ([\d.]+),([\d.]+)$/.exec(String(command).trim());
  return answer
    ? { result: "spot", x: Number(answer[1]), y: Number(answer[2]), display: null, ms: 12 }
    : { result: "noAnswer", code: 1 };
}

function sampleActivity(role: Role): ActivityEvent[] {
  const now = Date.now();
  const minute = 60_000;
  const isPrimary = role === "primary";
  return [
    { id: 1, at: now - 52 * minute, until: now - 52 * minute, count: 1, kind: "started" },
    {
      id: 2,
      at: now - 42 * minute,
      until: now - 42 * minute,
      count: 1,
      kind: "connected",
      peer: isPrimary ? "macbook" : "bureau",
    },
    {
      id: 3,
      at: now - 34 * minute,
      until: now - 11 * minute,
      count: 14,
      kind: "switchedHere",
      names: [isPrimary ? "macbook" : "bureau"],
    },
    {
      id: 4,
      at: now - 5 * minute,
      until: now - 5 * minute,
      count: 1,
      kind: isPrimary ? "connected" : "locked",
      peer: isPrimary ? "pc-salon" : undefined,
    },
    {
      id: 5,
      at: now - 2 * minute,
      until: now - 2 * minute,
      count: 1,
      kind: "switchedTo",
      peer: isPrimary ? "macbook" : "bureau",
    },
  ];
}

function latency(state: MockState): LatencyInfo {
  const now = Date.now();
  return {
    peers: connectionOf(state).connected.map((peer, index) => ({
      name: peer.name,
      samples: Array.from({ length: 30 }, (_, i) => ({
        at: now - (30 - i) * 2000,
        ms: 2 + index * 3 + Math.abs(Math.sin(i * 0.7 + index)) * 4,
      })),
    })),
  };
}

function pairing(state: MockState, action: unknown): PairingState {
  if (action === "start") {
    state.pairingStartedAt = Date.now();
  }
  if (action === "cancel") {
    state.pairingStartedAt = null;
  }
  const startedAt = state.pairingStartedAt;
  return startedAt === null
    ? { state: "idle" }
    : Date.now() - startedAt > PAIRING_MS
      ? { state: "paired", name: "portable" }
      : { state: "waiting", code: "482913", expires: startedAt + 120_000 };
}

function profilesInfo(state: MockState): ProfilesInfo {
  const current = JSON.stringify(state.config);
  const names = Object.keys(state.profiles).sort();
  return {
    profiles: names,
    active: names.find(name => JSON.stringify(state.profiles[name]) === current) ?? null,
  };
}

function saveProfile(state: MockState, name: unknown) {
  state.profiles[String(name)] = copyAsJson(state.config);
  return profilesInfo(state);
}

function deleteProfile(state: MockState, name: unknown) {
  delete state.profiles[String(name)];
  return profilesInfo(state);
}

function applyProfile(state: MockState, name: unknown) {
  const profile = state.profiles[String(name)];
  if (profile) {
    state.config = copyAsJson(profile);
  }
  return restart(state);
}

function clearActivity(state: MockState) {
  state.activity = [];
  state.activityVersion++;
  return null;
}

function restart(state: MockState) {
  state.started = Date.now();
  return { restart: true };
}

function save(state: MockState, args: InvokeArgs | undefined) {
  state.config = copyAsJson((args as { config: BaskulConfig }).config);
  return restart(state);
}

function startDaemon(state: MockState) {
  setTimeout(() => {
    state.scenario = "connected";
    state.started = Date.now();
  }, START_MS);
  return null;
}

function handle(state: MockState, cmd: string, args: InvokeArgs | undefined): unknown {
  const payload = (args ?? {}) as Record<string, unknown>;
  const commands: Record<string, () => unknown> = {
    "daemon_status": () => status(state),
    "load_settings": () => info(state),
    "save_settings": () => save(state, args),
    "restart_daemon": () => restart(state),
    "read_log": () => logTail(),
    "network_info": () => network(),
    "capture_hotkey": () => capture(state, payload.action),
    "switch_to": () => switchTo(state, payload.to),
    "test_arrival_command": () => testArrivalCommand(payload.command),
    "update_action": () => updateAction(state, payload.action),
    "start_daemon": () => startDaemon(state),
    "window_button_layout": () => param("buttons"),
    "launch_options": () => ({ welcome: param("welcome") !== null }),
    "read_activity": () => ({ events: state.activity }),
    "clear_activity": () => clearActivity(state),
    "read_latency": () => latency(state),
    "pairing": () => pairing(state, payload.action),
    "join_primary": () => ({ ...restart(state), primary: "bureau" }),
    "list_profiles": () => profilesInfo(state),
    "save_profile": () => saveProfile(state, payload.name),
    "delete_profile": () => deleteProfile(state, payload.name),
    "apply_profile": () => applyProfile(state, payload.name),
    "export_settings": () => null,
    "import_settings": () => restart(state),
    "plugin:dialog|save": () => null,
    "plugin:dialog|open": () => null,
    "open_config_file": () => null,
    "open_log_file": () => null,
    "plugin:window|is_maximized": () => false,
    "plugin:window|minimize": () => null,
    "plugin:window|toggle_maximize": () => null,
    "plugin:window|close": () => null,
    "plugin:app|version": () => VERSION,
    "plugin:opener|open_url": () => window.open(String(payload.url), "_blank") && null,
  };
  const command = commands[cmd];
  if (!command) {
    console.warn(`Faux backend : commande inconnue ${cmd}`, args);
  }
  return command ? command() : null;
}

// Les boutons de macOS sont ceux du système : dessinés ici pour voir la place qu'ils prennent
function drawTrafficLights() {
  const lights = document.createElement("div");
  lights.style.cssText =
    "position: fixed; top: 19px; left: 16px; z-index: 200; width: 54px; height: 14px; pointer-events: none;" +
    ["#ff5f57", "#febc2e", "#28c840"]
      .map(
        (color, index) =>
          `radial-gradient(circle 6px at ${7 + index * 20}px 7px, ${color} 96%, transparent)`
      )
      .join()
      .replace(/^/, " background: ");
  document.body.append(lights);
}

function mockSystem(os: string) {
  const agents: Record<string, string> = { windows: "Windows", macos: "Mac", linux: "Linux" };
  Object.defineProperty(navigator, "userAgent", { value: agents[os] });
  if (os === "macos") {
    drawTrafficLights();
  }
}

export function installTauriMock() {
  const role: Role = param("role") === "secondary" ? "secondary" : "primary";
  const state: MockState = {
    scenario: scenarioFromUrl(),
    config: defaultConfig(role),
    started: Date.now(),
    activePeer: role === "primary" ? "macbook" : null,
    captureStartedAt: null,
    pairingStartedAt: null,
    profiles: {},
    activity: sampleActivity(role),
    activityVersion: 1,
    updateAllStartedAt: null,
    goBackStartedAt: null,
  };
  state.profiles = { Bureau: copyAsJson(state.config) };
  mockSystem(osFromUrl(role));
  mockWindows("main");
  mockIPC((cmd, args) => handle(state, cmd, args), { shouldMockEvents: true });
}
