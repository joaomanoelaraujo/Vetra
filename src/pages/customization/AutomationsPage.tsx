import { invoke } from "@tauri-apps/api/core";
import { Zap } from "lucide-react";
import { useEffect, useState } from "react";
import { Link } from "react-router-dom";

import { PageHeader } from "../../components/ui/PageHeader";
import { useProfilesStore } from "../../store/profilesStore";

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

export function AutomationsPage() {
  const { profiles, automationEnabled, refresh, refreshAutomationEnabled, setAutomationEnabled } = useProfilesStore();
  const [foregroundExe, setForegroundExe] = useState<string | null>(null);

  useEffect(() => {
    refresh();
    refreshAutomationEnabled();
  }, [refresh, refreshAutomationEnabled]);

  useEffect(() => {
    if (!automationEnabled) return;
    const interval = setInterval(() => {
      invoke<string | null>("get_foreground_executable")
        .then(setForegroundExe)
        .catch(() => setForegroundExe(null));
    }, 2000);
    return () => clearInterval(interval);
  }, [automationEnabled]);

  const linkedProfiles = profiles.filter((p) => p.linkedExecutable);
  const matched = linkedProfiles.find((p) => p.linkedExecutable === foregroundExe);

  return (
    <div>
      <PageHeader
        title="Automações"
        description="Alterna automaticamente para o perfil vinculado ao aplicativo em primeiro plano."
      />
      <div className="p-5">
        <div className="mb-4 flex items-center justify-between rounded-lg border border-border bg-surface px-5 py-4">
          <div className="pr-6">
            <div className="text-sm font-medium text-primary">Alternância automática por aplicativo</div>
            <div className="mt-0.5 text-xs text-secondary">
              Desativado por padrão. Quando ativo, a cada ~2s o Vetra verifica qual executável está em primeiro
              plano no Windows e, se ele estiver vinculado a um perfil (em Perfis), reaplica o DPI/polling rate
              desse perfil automaticamente — só se um dispositivo confirmado estiver conectado.
            </div>
          </div>
          <Switch checked={automationEnabled} onChange={setAutomationEnabled} />
        </div>

        {automationEnabled && (
          <div className="mb-4 rounded-lg border border-border bg-surface px-5 py-3">
            <div className="text-xs text-tertiary">Aplicativo em primeiro plano (detectado agora)</div>
            <div className="mt-1 flex items-center justify-between">
              <span className="text-sm font-medium text-primary">{foregroundExe ?? "—"}</span>
              {matched ? (
                <span className="rounded-full bg-success-muted px-2 py-0.5 text-xs font-medium text-success">
                  perfil "{matched.name}" vinculado
                </span>
              ) : (
                <span className="rounded-full bg-surface-hover px-2 py-0.5 text-xs font-medium text-tertiary">
                  nenhum perfil vinculado
                </span>
              )}
            </div>
          </div>
        )}

        <div className="rounded-lg border border-border bg-surface">
          <div className="border-b border-border px-5 py-3 text-xs font-medium text-tertiary">
            Perfis com executável vinculado
          </div>
          {linkedProfiles.length === 0 ? (
            <div className="flex flex-col items-center gap-2 px-5 py-8 text-center">
              <Zap size={18} className="text-tertiary" />
              <p className="text-sm text-secondary">
                Nenhum perfil tem um executável vinculado ainda.{" "}
                <Link to="/perfis" className="text-accent hover:underline">
                  Vincule um em Perfis
                </Link>
                .
              </p>
            </div>
          ) : (
            linkedProfiles.map((p) => (
              <div key={p.id} className="flex items-center justify-between border-b border-border px-5 py-2.5 last:border-b-0">
                <span className="text-sm text-secondary">{p.linkedExecutable}</span>
                <span className="text-sm font-medium text-primary">{p.name}</span>
              </div>
            ))
          )}
        </div>

        <p className="mt-4 text-xs text-tertiary">
          A detecção roda só nesta máquina, via a janela em primeiro plano do Windows — não envolve o protocolo HID
          do mouse. A troca de fato (escrever DPI/polling rate) é a mesma rotina validada em hardware que o botão
          "Aplicar" de Perfis usa.
        </p>
      </div>
    </div>
  );
}
