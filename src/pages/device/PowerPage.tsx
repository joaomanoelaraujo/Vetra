import { BatteryCharging, BatteryWarning } from "lucide-react";
import { useEffect } from "react";

import { BatterySparkline } from "../../components/charts/BatterySparkline";
import { EmptyState } from "../../components/ui/EmptyState";
import { PageHeader } from "../../components/ui/PageHeader";
import { formatAutonomyHours, formatBatteryLevel, formatChargingState, formatRelativeTimestamp } from "../../lib/types";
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
  const batteryHistory = useDeviceStore((s) => s.batteryHistory);
  const refreshBatteryHistory = useDeviceStore((s) => s.refreshBatteryHistory);
  const settings = useDeviceStore((s) => s.settings);
  const refreshSettings = useDeviceStore((s) => s.refreshSettings);
  const device = activeDevice(devices);

  useEffect(() => {
    refreshBatteryHistory();
    const interval = setInterval(refreshBatteryHistory, 30_000);
    return () => clearInterval(interval);
  }, [refreshBatteryHistory]);

  useEffect(() => {
    refreshSettings();
  }, [refreshSettings]);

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
  const lowThreshold = settings?.batteryLowThreshold ?? 20;
  const criticalThreshold = settings?.batteryCriticalThreshold ?? 10;
  const low = percentageValue !== null && percentageValue <= lowThreshold;
  const critical = percentageValue !== null && percentageValue <= criticalThreshold;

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
              <InfoRow
                label="Autonomia estimada"
                value={
                  batteryHistory?.estimatedAutonomyHours != null
                    ? formatAutonomyHours(batteryHistory.estimatedAutonomyHours)
                    : "Indisponível — histórico insuficiente"
                }
              />
              <InfoRow
                label="Última carga completa"
                value={
                  batteryHistory?.lastFullChargeAt != null
                    ? formatRelativeTimestamp(batteryHistory.lastFullChargeAt)
                    : "Ainda não observada nesta instalação"
                }
              />
              {batteryHistory?.averageDischargePctPerHour != null && (
                <InfoRow
                  label="Consumo médio"
                  value={`${batteryHistory.averageDischargePctPerHour.toFixed(1)}%/h`}
                />
              )}
            </div>

            {batteryHistory && batteryHistory.samples.length >= 2 && (
              <div className="mt-4 rounded-lg border border-border bg-surface px-4 py-3">
                <div className="mb-2 text-xs font-medium text-tertiary">
                  Histórico de bateria ({batteryHistory.samples.length} leituras)
                </div>
                <BatterySparkline samples={batteryHistory.samples} />
              </div>
            )}

            <p className="mt-4 text-xs text-tertiary">
              Estes valores vêm de um relatório assíncrono que o próprio mouse envia periodicamente (a cada poucos
              segundos, observado nesta sessão); não é uma leitura sob demanda. Autonomia estimada e consumo médio só
              aparecem depois que houver um período real de descarga registrado localmente (ver TESTING.md) — logo
              após instalar, ou enquanto o mouse estiver carregando, eles ficam indisponíveis por padrão.
            </p>
          </>
        )}
      </div>
    </div>
  );
}
