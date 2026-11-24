import { RefreshCw, Stethoscope } from "lucide-react";
import { useEffect } from "react";

import { EmptyState } from "../../components/ui/EmptyState";
import { PageHeader } from "../../components/ui/PageHeader";
import { formatVidPid } from "../../lib/types";
import { useDeviceStore } from "../../store/deviceStore";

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
    </div>
  );
}
