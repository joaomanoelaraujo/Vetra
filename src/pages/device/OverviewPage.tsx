import { MousePointer2 } from "lucide-react";
import { Link } from "react-router-dom";

import { PageHeader } from "../../components/ui/PageHeader";
import { EmptyState } from "../../components/ui/EmptyState";
import { activeDevice, useDeviceStore } from "../../store/deviceStore";
import { formatVidPid } from "../../lib/types";

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between border-b border-border px-5 py-3 last:border-b-0">
      <span className="text-sm text-secondary">{label}</span>
      <span className="tabular-nums text-sm font-medium text-primary">{value}</span>
    </div>
  );
}

export function OverviewPage() {
  const devices = useDeviceStore((s) => s.devices);
  const device = activeDevice(devices);

  return (
    <div>
      <PageHeader title="Visão geral" description="Status atual do dispositivo conectado." />

      {!device ? (
        <EmptyState
          icon={MousePointer2}
          title="Nenhum mouse compatível conectado"
          description={
            devices.length > 0
              ? `${devices.length} dispositivo(s) HID detectado(s), nenhum reconhecido como suportado ainda. Veja a lista completa em Diagnóstico.`
              : "Conecte o Attack Shark X11 por cabo ou pelo receptor 2.4GHz para começar."
          }
        />
      ) : (
        <div className="p-5">
          <div className="flex items-center gap-3 rounded-lg border border-border bg-surface px-5 py-4">
            <div className="flex h-10 w-10 items-center justify-center rounded-md bg-surface-hover text-secondary">
              <MousePointer2 size={18} />
            </div>
            <div className="min-w-0 flex-1">
              <div className="truncate text-md font-medium text-primary">{device.displayName}</div>
              <div className="text-xs text-tertiary">{formatVidPid(device)}</div>
            </div>
            <span className="rounded-full bg-warning-muted px-2 py-0.5 text-xs font-medium text-warning">
              Suporte experimental
            </span>
          </div>

          <div className="mt-4 rounded-lg border border-border bg-surface">
            <InfoRow label="Conexão" value={device.connection === "usb" ? "USB" : "Receptor 2.4GHz"} />
            <InfoRow label="DPI atual" value="Indisponível nesta versão" />
            <InfoRow label="Polling rate" value="Indisponível nesta versão" />
            <InfoRow label="Perfil ativo" value="Indisponível nesta versão" />
            <InfoRow label="Bateria" value="Indisponível nesta versão" />
          </div>

          <p className="mt-4 text-xs text-tertiary">
            O protocolo deste dispositivo foi implementado a partir de documentação de terceiros e ainda não foi
            validado em hardware real. Leitura de estado ao vivo chega em uma fase posterior — veja{" "}
            <Link to="/diagnostico" className="text-accent hover:underline">
              Diagnóstico
            </Link>{" "}
            para a enumeração HID bruta.
          </p>
        </div>
      )}
    </div>
  );
}
