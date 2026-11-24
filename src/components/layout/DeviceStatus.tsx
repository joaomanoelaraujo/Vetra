import { Mouse } from "lucide-react";

import { formatBatteryLevel, type DeviceInfo, type DeviceState } from "../../lib/types";

const CONNECTION_LABEL: Record<DeviceInfo["connection"], string> = {
  usb: "USB",
  wireless24Ghz: "2.4GHz",
  bluetooth: "Bluetooth",
  unknown: "—",
};

export function DeviceStatus({ device, liveState }: { device: DeviceInfo | null; liveState: DeviceState | null }) {
  const batteryLabel =
    liveState && liveState.identity.kind !== "mismatch" ? formatBatteryLevel(liveState.battery) : "bateria indisponível";

  return (
    <div className="flex items-center gap-2.5 border-t border-border px-3 py-2.5">
      <div className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md bg-surface text-secondary">
        <Mouse size={14} />
      </div>
      <div className="min-w-0 flex-1">
        <div className="truncate text-sm font-medium text-primary">
          {device ? device.displayName : "Nenhum dispositivo"}
        </div>
        <div className="truncate text-xs text-tertiary">
          {device ? `${CONNECTION_LABEL[device.connection]} · ${batteryLabel}` : "Desconectado"}
        </div>
      </div>
      <span
        className={`h-1.5 w-1.5 shrink-0 rounded-full ${device ? "bg-success" : "bg-tertiary"}`}
        aria-hidden
      />
    </div>
  );
}
