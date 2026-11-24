import { Gauge } from "lucide-react";
import { useState } from "react";

import { EmptyState } from "../../components/ui/EmptyState";
import { PageHeader } from "../../components/ui/PageHeader";
import { activeDevice, useDeviceStore } from "../../store/deviceStore";

const POLLING_RATES = [
  { hz: 125, label: "125 Hz", note: "Economia de energia" },
  { hz: 250, label: "250 Hz", note: "Escritório" },
  { hz: 500, label: "500 Hz", note: "Jogos" },
  { hz: 1000, label: "1000 Hz", note: "eSports" },
];

export function PerformancePage() {
  const devices = useDeviceStore((s) => s.devices);
  const liveState = useDeviceStore((s) => s.liveState);
  const setPollingRate = useDeviceStore((s) => s.setPollingRate);
  const device = activeDevice(devices);

  const [pending, setPending] = useState<number | null>(null);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);

  if (!device) {
    return (
      <div>
        <PageHeader title="Desempenho" description="DPI, polling rate e configurações do sensor." />
        <EmptyState
          icon={Gauge}
          title="Nenhum dispositivo conectado"
          description="Conecte o Attack Shark X11 para configurar o desempenho."
        />
      </div>
    );
  }

  const confirmed = liveState?.identity.kind === "confirmed";

  async function applyRate(hz: number) {
    setPending(hz);
    setFeedback(null);
    try {
      await setPollingRate(hz);
      setFeedback({ ok: true, text: `Polling rate definido para ${hz} Hz e confirmado pelo dispositivo.` });
    } catch (err) {
      setFeedback({ ok: false, text: String(err) });
    } finally {
      setPending(null);
    }
  }

  return (
    <div>
      <PageHeader title="Desempenho" description="Polling rate do Attack Shark X11." />
      <div className="p-5">
        {!confirmed && (
          <div className="mb-4 rounded-md border border-warning/30 bg-warning-muted px-3 py-2 text-sm text-warning">
            Identidade do dispositivo ainda não confirmada — alterações ficam desabilitadas até o primeiro relatório
            do mouse chegar (veja Visão geral).
          </div>
        )}

        <div className="rounded-lg border border-border bg-surface px-5 py-4">
          <div className="mb-3 flex items-center justify-between">
            <span className="text-sm font-medium text-primary">Polling rate</span>
            <span className="tabular-nums text-xs text-tertiary">
              {liveState?.pollingRateHz ? `Atual: ${liveState.pollingRateHz} Hz` : "Não alterado nesta sessão"}
            </span>
          </div>
          <div className="grid grid-cols-4 gap-2">
            {POLLING_RATES.map((r) => {
              const isActive = liveState?.pollingRateHz === r.hz;
              return (
                <button
                  key={r.hz}
                  type="button"
                  disabled={!confirmed || pending !== null}
                  onClick={() => applyRate(r.hz)}
                  className={`flex flex-col items-center gap-0.5 rounded-md border px-2 py-2.5 text-xs transition-colors duration-100 disabled:cursor-not-allowed disabled:opacity-40 ${
                    isActive
                      ? "border-accent bg-accent-muted text-accent"
                      : "border-border text-secondary hover:bg-surface-hover hover:text-primary"
                  }`}
                >
                  <span className="font-medium">{pending === r.hz ? "Enviando..." : r.label}</span>
                  <span className="text-tertiary">{r.note}</span>
                </button>
              );
            })}
          </div>
        </div>

        {feedback && (
          <div
            className={`mt-3 rounded-md border px-3 py-2 text-sm ${
              feedback.ok ? "border-success/30 bg-success-muted text-success" : "border-danger/30 bg-danger-muted text-danger"
            }`}
          >
            {feedback.text}
          </div>
        )}

        <p className="mt-4 text-xs text-tertiary">
          Cada clique envia um comando real ao mouse e espera a confirmação (ACK) que o próprio firmware devolve
          antes de considerar a alteração bem-sucedida — nenhum valor é marcado como aplicado sem essa confirmação.
          DPI, debounce, lift-off distance e configurações de suspensão ainda não têm controle de escrita nesta
          versão — ver ROADMAP.md (Fase 7).
        </p>
      </div>
    </div>
  );
}
