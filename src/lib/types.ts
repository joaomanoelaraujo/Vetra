export type ConnectionType = "usb" | "wireless24Ghz" | "bluetooth" | "unknown";
export type ConnectionState = "connected" | "disconnected" | "unsupported";

export interface DeviceCapabilities {
  batteryLevel: boolean;
  batteryPercentageContinuous: boolean;
  chargingState: boolean;
  dpiStages: boolean;
  dpiStageColors: boolean;
  pollingRate: boolean;
  debounceTime: boolean;
  liftOffDistance: boolean;
  motionSync: boolean;
  angleSnapping: boolean;
  buttonRemapping: boolean;
  onboardMacroStorage: boolean;
  onboardProfileStorage: boolean;
  lighting: boolean;
  lightingEffects: boolean;
  lightingZones: number;
  chargingDockLighting: boolean;
  sleepTimer: boolean;
  wirelessReceiver: boolean;
  bluetooth: boolean;
}

export interface DeviceInfo {
  id: string;
  displayName: string;
  vendorId: number;
  productId: number;
  connection: ConnectionType;
  connectionState: ConnectionState;
  capabilities: DeviceCapabilities;
}

export function formatVidPid(d: Pick<DeviceInfo, "vendorId" | "productId">): string {
  const hex = (n: number) => n.toString(16).padStart(4, "0").toUpperCase();
  return `${hex(d.vendorId)}:${hex(d.productId)}`;
}

export type BatteryLevel =
  | { kind: "percentage"; value: number }
  | { kind: "discrete"; value: { step: number; ofSteps: number } }
  | { kind: "unknown" };

export type ChargingState = "charging" | "notCharging" | "unknown";

/// Mirrors the Rust `DeviceIdentity` enum — see HARDWARE.md for why VID/PID
/// alone cannot confirm a connected unit is actually an X11.
export type DeviceIdentity =
  | { kind: "unconfirmed" }
  | { kind: "confirmed" }
  | { kind: "mismatch"; deviceId: number };

export interface DeviceState {
  info: DeviceInfo;
  identity: DeviceIdentity;
  battery: BatteryLevel;
  charging: ChargingState;
  activeDpi: number | null;
  activeProfile: string | null;
  pollingRateHz: number | null;
}

export function formatBatteryLevel(b: BatteryLevel): string {
  switch (b.kind) {
    case "percentage":
      return `${b.value}%`;
    case "discrete":
      return `${b.value.step}/${b.value.ofSteps}`;
    case "unknown":
      return "Desconhecida";
  }
}

export function formatChargingState(c: ChargingState): string {
  switch (c) {
    case "charging":
      return "Carregando";
    case "notCharging":
      return "Não carregando";
    case "unknown":
      return "Desconhecido";
  }
}

export interface AppSettings {
  batteryLowThreshold: number;
  batteryCriticalThreshold: number;
  automationEnabled: boolean;
  widgetEnabled: boolean;
  widgetOffsetX: number | null;
  widgetOffsetY: number | null;
  rawInputEnabled: boolean;
  startMinimized: boolean;
}

export interface BatterySample {
  timestamp: number;
  percentage: number;
  charging: boolean;
}

export interface BatteryHistorySummary {
  samples: BatterySample[];
  averageDischargePctPerHour: number | null;
  estimatedAutonomyHours: number | null;
  lastFullChargeAt: number | null;
}

export function formatRelativeTimestamp(unixSeconds: number): string {
  const diffMs = Date.now() - unixSeconds * 1000;
  const diffMin = Math.round(diffMs / 60_000);
  if (diffMin < 1) return "agora mesmo";
  if (diffMin < 60) return `há ${diffMin} min`;
  const diffH = Math.round(diffMin / 60);
  if (diffH < 24) return `há ${diffH}h`;
  const diffD = Math.round(diffH / 24);
  return `há ${diffD} dia${diffD === 1 ? "" : "s"}`;
}

export function formatAutonomyHours(hours: number): string {
  if (hours < 1) return `${Math.round(hours * 60)} min`;
  return `${hours.toFixed(1)} h`;
}

export interface RawInputSnapshot {
  clicksByButton: [number, number, number, number, number]; // left, middle, right, back, forward
  scrollTicks: number;
  distancePx: number;
  observedHz: number | null;
  running: boolean;
}

export interface Profile {
  id: string;
  name: string;
  dpi: number | null;
  pollingRateHz: number | null;
  linkedExecutable: string | null;
}
