import { BatteryCharging, BatteryWarning } from "lucide-react";

import { EmptyState } from "../../components/ui/EmptyState";
import { PageHeader } from "../../components/ui/PageHeader";
import { formatBatteryLevel, formatChargingState } from "../../lib/types";
import { activeDevice, useDeviceStore } from "../../store/deviceStore";

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between border-b border-border px-5 py-3 last:border-b-0">
      <span className="text-sm text-secondary">{label}</span>
      <span className="tabular-nums text-sm font-medium text-primary">{value}</span>
    </div>
  );
}

export function PowerPage() {
  const devices = useDeviceStore((s) => s.devices);
  const liveState = useDeviceStore((s) => s.liveState);
  const device = activeDevice(devices);

  if (!device) {
    return (
      <div>
        <PageHeader title="Energia" description="Bateria, carregamento e autonomia." />
        <EmptyState
          icon={BatteryCharging}
          title="Nenhum dispositivo conectado"
          description="Conecte o Attack Shark X11 para ver o estado real da bateria."
        />
      </div>
    );
  }

  const percentageValue = liveState?.battery.kind === "percentage" ? liveState.battery.value : null;
  const low = percentageValue !== null && percentageValue <= 20;
  const critical = percentageValue !== null && percentageValue <= 10;

  return (
    <div>
      <PageHeader title="Energia" description="Bateria e estado de carregamento, lidos diretamente do dispositivo." />
      <div className="p-5">
        {!liveState || liveState.identity.kind !== "confirmed" ? (
          <EmptyState
            icon={BatteryCharging}
            title="Aguardando confirmação de identidade"
            description="O dispositivo ainda não enviou um relatório que confirme ser um Attack Shark X11 — a leitura de bateria só é exibida após essa confirmação, para evitar mostrar dados de um modelo diferente."
          />
        ) : (
          <>
            {critical && (
              <div className="mb-4 flex items-center gap-2 rounded-md border border-danger/30 bg-danger-muted px-3 py-2 text-sm text-danger">
                <BatteryWarning size={15} />
                Bateria crítica ({percentageValue}%) — considere carregar o mouse.
              </div>
            )}
            {low && !critical && (
              <div className="mb-4 flex items-center gap-2 rounded-md border border-warning/30 bg-warning-muted px-3 py-2 text-sm text-warning">
                <BatteryWarning size={15} />
                Bateria fraca ({percentageValue}%).
              </div>
            )}
            <div className="rounded-lg border border-border bg-surface">
              <InfoRow label="Nível de bateria" value={formatBatteryLevel(liveState.battery)} />
              <InfoRow label="Estado de carregamento" value={formatChargingState(liveState.charging)} />
              <InfoRow label="Autonomia estimada" value="Indisponível — histórico insuficiente" />
              <InfoRow label="Última carga completa" value="Indisponível nesta versão" />
            </div>
            <p className="mt-4 text-xs text-tertiary">
              Estes valores vêm de um relatório assíncrono que o próprio mouse envia periodicamente (a cada poucos
              segundos, observado nesta sessão); não é uma leitura sob demanda. Histórico de bateria, consumo médio e
              autonomia estimada exigem persistência local, ainda não implementada — ver ROADMAP.md (Fase 4).
            </p>
          </>
        )}
      </div>
    </div>
  );
}
