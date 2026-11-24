import { RefreshCw, Stethoscope } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";

import { EmptyState } from "../../components/ui/EmptyState";
import { PageHeader } from "../../components/ui/PageHeader";
import { formatVidPid } from "../../lib/types";
import { useDeviceStore } from "../../store/deviceStore";
import { useStatisticsStore } from "../../store/statisticsStore";

const BUTTON_LABELS: Record<number, string> = {
  0: "Esquerdo",
  1: "Meio",
  2: "Direito",
  3: "Voltar",
  4: "Avançar",
};

/** Click/scroll/move test lab, entirely in the webview (no HID protocol
 * involved) — exercises the same pointer the OS hands every app, not a raw
 * USB capture. The "observed rate" below is bounded by how the OS/WebView
 * coalesces pointer events for rendering, so it reads lower than the
 * device's actual wire polling rate at anything above ~125-250Hz; it's
 * useful as a relative sanity check, not as a replacement for the
 * documented hardware-validated polling rate in Desempenho/HARDWARE.md. */
function InputTestLab() {
  const [lastButton, setLastButton] = useState<number | null>(null);
  const [scrollTicks, setScrollTicks] = useState(0);
  const [observedHz, setObservedHz] = useState<number | null>(null);
  const timestamps = useRef<number[]>([]);
  const flashTimeout = useRef<ReturnType<typeof setTimeout> | null>(null);

  function flashButton(button: number) {
    setLastButton(button);
    if (flashTimeout.current) clearTimeout(flashTimeout.current);
    flashTimeout.current = setTimeout(() => setLastButton(null), 400);
  }

  function handleMove() {
    const now = performance.now();
    timestamps.current.push(now);
    const cutoff = now - 1000;
    timestamps.current = timestamps.current.filter((t) => t >= cutoff);
    if (timestamps.current.length >= 2) {
      const span = (timestamps.current[timestamps.current.length - 1] - timestamps.current[0]) / 1000;
      setObservedHz(span > 0 ? Math.round((timestamps.current.length - 1) / span) : null);
    }
  }

  return (
    <div className="rounded-lg border border-border bg-surface px-5 py-4">
      <div className="mb-3 text-sm font-medium text-primary">Laboratório de cliques, scroll e taxa de eventos</div>
      <div
        className="flex h-32 cursor-crosshair select-none items-center justify-center rounded-md border border-dashed border-border bg-bg text-center text-xs text-tertiary"
        onMouseDown={(e) => flashButton(e.button)}
        onAuxClick={(e) => flashButton(e.button)}
        onContextMenu={(e) => e.preventDefault()}
        onWheel={() => setScrollTicks((n) => n + 1)}
        onMouseMove={handleMove}
      >
        Clique (qualquer botão), gire o scroll ou mova o cursor aqui
      </div>
      <div className="mt-3 grid grid-cols-3 gap-2 text-center">
        <div className="rounded-md border border-border px-2 py-2">
          <div className="text-xs text-tertiary">Último botão</div>
          <div className="mt-0.5 text-sm font-medium text-primary">
            {lastButton !== null ? (BUTTON_LABELS[lastButton] ?? `#${lastButton}`) : "—"}
          </div>
        </div>
        <div className="rounded-md border border-border px-2 py-2">
          <div className="text-xs text-tertiary">Scroll (ticks)</div>
          <div className="mt-0.5 text-sm font-medium tabular-nums text-primary">{scrollTicks}</div>
        </div>
        <div className="rounded-md border border-border px-2 py-2">
          <div className="text-xs text-tertiary">Taxa observada (WebView)</div>
          <div className="mt-0.5 text-sm font-medium tabular-nums text-primary">{observedHz ? `${observedHz} Hz` : "—"}</div>
        </div>
      </div>
      <p className="mt-3 text-xs text-tertiary">
        Isto mede eventos de ponteiro do WebView, não uma captura USB — sub-reporta frequências altas por causa do
        coalescing de eventos do SO. Para uma contagem real via Windows Raw Input, específica ao Attack Shark X11 e
        que funciona mesmo com esta janela fechada, ative em{" "}
        <Link to="/estatisticas" className="text-accent hover:underline">
          Estatísticas → Contagem do sistema
        </Link>
        .
      </p>
    </div>
  );
}

/** Raw Input observed report rate — reads the same backend snapshot the
 * Estatísticas page toggles on, if it's already enabled, so this page
 * doesn't need its own duplicate on/off switch. */
function RawInputRateCard() {
  const { rawInputEnabled, rawInputSnapshot, refreshRawInputEnabled, refreshRawInputSnapshot } = useStatisticsStore();

  useEffect(() => {
    refreshRawInputEnabled();
  }, [refreshRawInputEnabled]);

  useEffect(() => {
    if (!rawInputEnabled) return;
    refreshRawInputSnapshot();
    const interval = setInterval(refreshRawInputSnapshot, 1000);
    return () => clearInterval(interval);
  }, [rawInputEnabled, refreshRawInputSnapshot]);

  if (!rawInputEnabled) return null;

  return (
    <div className="mt-4 rounded-lg border border-border bg-surface px-5 py-3">
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium text-primary">Taxa de relatório observada (Raw Input, específica ao X11)</span>
        <span className="tabular-nums text-sm font-medium text-primary">
          {rawInputSnapshot?.observedHz ? `${rawInputSnapshot.observedHz.toFixed(0)} Hz` : "—"}
        </span>
      </div>
    </div>
  );
}

export function DiagnosticsPage() {
  const { devices, loading, error, refresh } = useDeviceStore();

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <div>
      <PageHeader
        title="Diagnóstico"
        description="Enumeração real dos dispositivos HID presentes no sistema — inclui dispositivos não suportados, para fins de solução de problemas."
      />
      <div className="flex items-center justify-between px-6 pt-4">
        <span className="text-xs text-tertiary">{devices.length} dispositivo(s) encontrado(s)</span>
        <button
          type="button"
          onClick={() => refresh()}
          disabled={loading}
          className="flex items-center gap-1.5 rounded-md border border-border px-2.5 py-1.5 text-xs font-medium text-secondary transition-colors duration-100 hover:bg-surface-hover hover:text-primary disabled:opacity-50"
        >
          <RefreshCw size={13} className={loading ? "animate-spin" : ""} />
          Atualizar
        </button>
      </div>

      {error && (
        <div className="mx-6 mt-3 rounded-md border border-danger/30 bg-danger-muted px-3 py-2 text-sm text-danger">
          Falha ao enumerar dispositivos: {error}
        </div>
      )}

      {!error && devices.length === 0 && !loading && (
        <EmptyState icon={Stethoscope} title="Nenhum dispositivo HID encontrado" description="" />
      )}

      {devices.length > 0 && (
        <div className="m-6 overflow-hidden rounded-lg border border-border">
          <table className="w-full text-left text-sm">
            <thead>
              <tr className="border-b border-border bg-surface text-xs text-tertiary">
                <th className="px-4 py-2.5 font-medium">Nome</th>
                <th className="px-4 py-2.5 font-medium">VID:PID</th>
                <th className="px-4 py-2.5 font-medium">Status</th>
              </tr>
            </thead>
            <tbody>
              {devices.map((d) => (
                <tr key={d.id} className="border-b border-border last:border-b-0">
                  <td className="truncate px-4 py-2.5 text-primary">{d.displayName}</td>
                  <td className="px-4 py-2.5 tabular-nums text-secondary">{formatVidPid(d)}</td>
                  <td className="px-4 py-2.5">
                    {d.connectionState === "connected" ? (
                      <span className="rounded-full bg-success-muted px-2 py-0.5 text-xs font-medium text-success">
                        Reconhecido
                      </span>
                    ) : (
                      <span className="rounded-full bg-surface-hover px-2 py-0.5 text-xs font-medium text-tertiary">
                        Não suportado
                      </span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <div className="mx-6 mb-6">
        <InputTestLab />
        <RawInputRateCard />
      </div>
    </div>
  );
}
