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
