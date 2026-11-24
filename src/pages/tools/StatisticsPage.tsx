import { BarChart3, RotateCcw } from "lucide-react";
import { useEffect } from "react";

import { PageHeader } from "../../components/ui/PageHeader";
import { BUTTON_NAMES, useStatisticsStore } from "../../store/statisticsStore";

function StatTile({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-border bg-surface px-4 py-3">
      <div className="text-xs text-tertiary">{label}</div>
      <div className="mt-1 text-xl font-medium tabular-nums text-primary">{value}</div>
    </div>
  );
}

function Switch({ checked, onChange }: { checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className={`relative h-5 w-9 shrink-0 rounded-full transition-colors duration-150 ${
        checked ? "bg-accent" : "bg-surface-active"
      }`}
    >
      <span
        className={`absolute top-0.5 h-4 w-4 rounded-full bg-white transition-transform duration-150 ${
          checked ? "translate-x-[18px]" : "translate-x-0.5"
        }`}
      />
    </button>
  );
}

function formatDuration(totalSeconds: number): string {
  const h = Math.floor(totalSeconds / 3600);
  const m = Math.floor((totalSeconds % 3600) / 60);
  const s = Math.floor(totalSeconds % 60);
  if (h > 0) return `${h}h ${m}min`;
  if (m > 0) return `${m}min ${s}s`;
  return `${s}s`;
}

function formatDistance(px: number): string {
  // A rough, device-agnostic conversion for an at-a-glance figure — not a
  // precise physical distance, since that depends on DPI and OS pointer
  // acceleration, neither of which this reading accounts for.
  const meters = px / 3780; // ~96 DPI reference
  if (meters < 1) return `${Math.round(px)} px`;
  return `${meters.toFixed(1)} m (aprox.)`;
}

function RawInputSection() {
  const {
    rawInputEnabled,
    rawInputSnapshot,
    rawInputError,
    refreshRawInputEnabled,
    setRawInputEnabled,
    resetRawInputStats,
  } = useStatisticsStore();

  useEffect(() => {
    refreshRawInputEnabled();
  }, [refreshRawInputEnabled]);

  const totalClicks = rawInputSnapshot?.clicksByButton.reduce((a, b) => a + b, 0) ?? 0;

  return (
    <div className="mb-6">
      <h2 className="mb-2 px-1 text-sm font-medium text-tertiary">Contagem do sistema (Raw Input)</h2>
      <div className="mb-3 flex items-center justify-between rounded-lg border border-border bg-surface px-5 py-4">
        <div className="pr-6">
          <div className="text-sm font-medium text-primary">Contar cliques/scroll/movimento do Attack Shark X11</div>
          <div className="mt-0.5 text-xs text-secondary">
            Desativado por padrão. Usa a API Raw Input do Windows, filtrando especificamente pelo VID/PID do X11 —
            conta em qualquer lugar do sistema (jogos inclusos), mesmo com a janela principal fechada. Nunca registra
            o teclado: só a página de uso genérico de mouse é registrada (ver `raw_input.rs`). Nada sai desta máquina.
          </div>
        </div>
        <Switch checked={rawInputEnabled} onChange={setRawInputEnabled} />
      </div>

      {rawInputError && (
        <div className="mb-3 rounded-md border border-danger/30 bg-danger-muted px-3 py-2 text-sm text-danger">{rawInputError}</div>
      )}

      {rawInputEnabled && (
        <>
          {!rawInputSnapshot?.running && (
            <div className="mb-3 rounded-md border border-warning/30 bg-warning-muted px-3 py-2 text-sm text-warning">
              O listener ainda não está ativo (ou falhou ao registrar) — ver os logs do app.
            </div>
          )}
          <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
            <StatTile label="Cliques totais" value={String(totalClicks)} />
            <StatTile label="Scroll (ticks)" value={String(rawInputSnapshot?.scrollTicks ?? 0)} />
            <StatTile label="Distância" value={formatDistance(rawInputSnapshot?.distancePx ?? 0)} />
            <StatTile
              label="Taxa observada"
              value={rawInputSnapshot?.observedHz ? `${rawInputSnapshot.observedHz.toFixed(0)} Hz` : "—"}
            />
          </div>
          <div className="mt-3 flex justify-end">
            <button
              type="button"
              onClick={resetRawInputStats}
              className="flex items-center gap-1.5 rounded-md border border-border px-2.5 py-1.5 text-xs font-medium text-secondary transition-colors duration-100 hover:bg-surface-hover hover:text-primary"
            >
              <RotateCcw size={13} />
              Zerar contadores do sistema
            </button>
          </div>
          <p className="mt-2 px-1 text-xs text-tertiary">
            "Taxa observada" é a frequência real de relatórios recebidos do dispositivo nos últimos segundos — não
            confunda com uma medição elétrica exata do polling rate configurado; é o que o SO efetivamente entregou.
          </p>
        </>
      )}
    </div>
  );
}

export function StatisticsPage() {
  const { enabled, setEnabled, clicksByButton, scrollTicks, distancePx, activeSeconds, since, reset } =
    useStatisticsStore();

  const totalClicks = Object.values(clicksByButton).reduce((a, b) => a + b, 0);

  return (
    <div>
      <PageHeader
        title="Estatísticas"
        description="Contagem de cliques, scroll, distância percorrida e tempo de uso — opcional e local."
      />
      <div className="p-5">
        <RawInputSection />

        <h2 className="mb-2 px-1 text-sm font-medium text-tertiary">Contagem local (WebView)</h2>
        <div className="mb-4 flex items-center justify-between rounded-lg border border-border bg-surface px-5 py-4">
          <div className="pr-6">
            <div className="text-sm font-medium text-primary">Coletar estatísticas enquanto o Vetra está aberto</div>
            <div className="mt-0.5 text-xs text-secondary">
              Desativado por padrão. Contabiliza apenas enquanto a janela do Vetra está em primeiro plano — útil como
              conferência cruzada com a contagem do sistema acima, ou quando o Raw Input estiver desativado. Nada sai
              desta máquina.
            </div>
          </div>
          <Switch checked={enabled} onChange={setEnabled} />
        </div>

        {!enabled ? (
          <div className="flex flex-col items-center gap-2 rounded-lg border border-dashed border-border px-5 py-10 text-center">
            <BarChart3 size={20} className="text-tertiary" />
            <p className="text-sm text-secondary">Ative a coleta acima para começar a contar.</p>
          </div>
        ) : (
          <>
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
              <StatTile label="Cliques totais" value={String(totalClicks)} />
              <StatTile label="Scroll (ticks)" value={String(scrollTicks)} />
              <StatTile label="Distância" value={formatDistance(distancePx)} />
              <StatTile label="Tempo ativo" value={formatDuration(activeSeconds)} />
            </div>

            <div className="mt-4 rounded-lg border border-border bg-surface">
              <div className="border-b border-border px-5 py-3 text-xs font-medium text-tertiary">
                Cliques por botão
              </div>
              {Object.entries(BUTTON_NAMES).map(([key, name]) => (
                <div key={key} className="flex items-center justify-between border-b border-border px-5 py-2.5 last:border-b-0">
                  <span className="text-sm text-secondary">{name}</span>
                  <span className="tabular-nums text-sm font-medium text-primary">{clicksByButton[Number(key)] ?? 0}</span>
                </div>
              ))}
            </div>

            <div className="mt-4 flex items-center justify-between">
              <span className="text-xs text-tertiary">Desde {new Date(since).toLocaleString("pt-BR")}</span>
              <button
                type="button"
                onClick={reset}
                className="flex items-center gap-1.5 rounded-md border border-border px-2.5 py-1.5 text-xs font-medium text-secondary transition-colors duration-100 hover:bg-surface-hover hover:text-primary"
              >
                <RotateCcw size={13} />
                Zerar contadores
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
