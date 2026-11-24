import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { BatteryCharging, Mouse, X } from "lucide-react";
import { useEffect, useState } from "react";

import { formatBatteryLevel, type DeviceState } from "./lib/types";

export function WidgetApp() {
  const [state, setState] = useState<DeviceState | null>(null);

  useEffect(() => {
    invoke<DeviceState | null>("get_device_state").then(setState).catch(() => {});
    const unlisten = listen<DeviceState>("device-state-changed", (e) => setState(e.payload));
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const confirmed = state?.identity.kind === "confirmed";
  const charging = confirmed && state?.charging === "charging";

  return (
    <div
      data-tauri-drag-region
      className="flex h-full w-full items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3 shadow-[var(--shadow-elevated)]"
    >
      <div data-tauri-drag-region className="flex items-center gap-2">
        <Mouse size={14} className={confirmed ? "text-primary" : "text-tertiary"} />
        <span className="tabular-nums text-sm font-medium text-primary">
          {confirmed && state ? formatBatteryLevel(state.battery) : "—"}
        </span>
        {charging && <BatteryCharging size={13} className="text-success" />}
      </div>
      <button
        type="button"
        onClick={() => invoke("set_widget_enabled", { enabled: false })}
        title="Ocultar widget (reative em Configurações)"
        className="text-tertiary hover:text-primary"
      >
        <X size={12} />
      </button>
    </div>
  );
}
