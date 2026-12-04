import { MousePointer2 } from "lucide-react";
import { Link } from "react-router-dom";

import { MousePreview } from "../../components/device/MousePreview";
import { PageHeader } from "../../components/ui/PageHeader";
import { EmptyState } from "../../components/ui/EmptyState";
import { activeDevice, useDeviceStore } from "../../store/deviceStore";
import { formatBatteryLevel, formatChargingState, formatVidPid } from "../../lib/types";

function batteryAccentColor(pct: number | null): string {
  if (pct === null) return "var(--color-tertiary)";
  if (pct <= 10) return "var(--color-danger)";
  if (pct <= 20) return "var(--color-warning)";
  return "var(--color-success)";
}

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
  const liveState = useDeviceStore((s) => s.liveState);
  const device = activeDevice(devices);

  const identity = liveState?.identity.kind ?? "unconfirmed";
  const badge =
    identity === "confirmed"
      ? { label: "X11 confirmado", cls: "bg-success-muted text-success" }
      : identity === "mismatch"
        ? { label: "Não é um X11", cls: "bg-danger-muted text-danger" }
        : { label: "Identidade não confirmada", cls: "bg-warning-muted text-warning" };

  const batteryPct = liveState?.battery.kind === "percentage" ? liveState.battery.value : null;
  const charging = liveState?.charging === "charging";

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
            <span className={`rounded-full px-2 py-0.5 text-xs font-medium ${badge.cls}`}>{badge.label}</span>
          </div>

          <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-[220px_1fr]">
            <div className="flex flex-col items-center justify-center gap-2 rounded-lg border border-border bg-surface p-4">
              <div className="h-[200px] w-[146px]">
                <MousePreview
                  connected={identity === "confirmed"}
                  charging={charging}
                  accentColor={batteryAccentColor(batteryPct)}
                />
              </div>
              <span className="text-center text-[11px] leading-tight text-tertiary">Ilustração, não uma foto do produto</span>
            </div>

            <div className="rounded-lg border border-border bg-surface">
              <InfoRow label="Conexão" value={device.connection === "usb" ? "USB" : "Receptor 2.4GHz"} />
              <InfoRow label="DPI atual" value={liveState?.activeDpi ? `${liveState.activeDpi}` : "Não alterado nesta sessão"} />
              <InfoRow
                label="Polling rate"
                value={liveState?.pollingRateHz ? `${liveState.pollingRateHz} Hz` : "Indisponível nesta versão"}
              />
              <InfoRow label="Perfil ativo" value={liveState?.activeProfile ?? "Indisponível nesta versão"} />
              <InfoRow
                label="Bateria"
                value={liveState ? formatBatteryLevel(liveState.battery) : "Aguardando leitura..."}
              />
              <InfoRow
                label="Carregamento"
                value={liveState ? formatChargingState(liveState.charging) : "Aguardando leitura..."}
              />
            </div>
          </div>

          <p className="mt-4 text-xs text-tertiary">
            Bateria e carregamento vêm de relatórios reais enviados pelo próprio mouse (canal Events do HID), lidos
            continuamente em segundo plano. DPI tem escrita, mas não leitura, do dispositivo — o valor mostrado aqui
            é apenas o que esta sessão escreveu. Veja{" "}
            <Link to="/desempenho" className="text-accent hover:underline">
              Desempenho
            </Link>{" "}
            para a configuração de polling rate, ou{" "}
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
