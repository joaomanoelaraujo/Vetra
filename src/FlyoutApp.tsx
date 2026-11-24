import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ExternalLink, Mouse } from "lucide-react";
import { useEffect, useState } from "react";

import { formatBatteryLevel, formatChargingState, formatVidPid, type DeviceState } from "./lib/types";

const CONNECTION_LABEL: Record<string, string> = {
  usb: "USB",
  wireless24Ghz: "Receptor 2.4GHz",
  bluetooth: "Bluetooth",
  unknown: "—",
};

function Row({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between border-b border-border px-4 py-2.5 last:border-b-0">
      <span className="text-sm text-secondary">{label}</span>
      <span className="tabular-nums text-sm font-medium text-primary">{value}</span>
    </div>
  );
}

export function FlyoutApp() {
  const [state, setState] = useState<DeviceState | null>(null);

  useEffect(() => {
    invoke<DeviceState | null>("get_device_state").then(setState).catch(() => {});
    const unlisten = listen<DeviceState>("device-state-changed", (e) => setState(e.payload));
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  return (
    <div className="flex h-screen flex-col overflow-hidden rounded-lg border border-border bg-bg text-primary">
      <div className="flex items-center gap-2 border-b border-border px-4 py-3">
        <span className="h-2 w-2 rounded-full bg-accent" aria-hidden />
        <span className="text-sm font-medium">Vetra</span>
      </div>

      {!state ? (
        <div className="flex flex-1 flex-col items-center justify-center gap-2 px-4 text-center">
          <Mouse size={20} className="text-tertiary" />
          <p className="text-sm text-secondary">Nenhum dispositivo conectado</p>
        </div>
      ) : (
        <>
          <div className="flex items-center gap-2.5 border-b border-border px-4 py-3">
            <div className="flex h-8 w-8 items-center justify-center rounded-md bg-surface text-secondary">
              <Mouse size={15} />
            </div>
            <div className="min-w-0 flex-1">
              <div className="truncate text-sm font-medium">{state.info.displayName}</div>
              <div className="text-xs text-tertiary">{formatVidPid(state.info)}</div>
            </div>
          </div>
          <div>
            <Row label="Bateria" value={formatBatteryLevel(state.battery)} />
            <Row label="Carregamento" value={formatChargingState(state.charging)} />
            <Row label="Autonomia estimada" value="Indisponível" />
            <Row label="Conexão" value={CONNECTION_LABEL[state.info.connection] ?? "—"} />
            <Row label="DPI atual" value="Indisponível" />
            <Row label="Perfil ativo" value={state.activeProfile ?? "Indisponível"} />
          </div>
        </>
      )}

      <div className="mt-auto border-t border-border p-3">
        <button
          type="button"
          onClick={() => invoke("show_main_window")}
          className="flex w-full items-center justify-center gap-1.5 rounded-md bg-accent px-3 py-2 text-xs font-medium text-on-accent transition-colors duration-100 hover:bg-accent-hover"
        >
          <ExternalLink size={13} />
          Abrir Vetra
        </button>
      </div>
    </div>
  );
}
