import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { useEffect, useState } from "react";

import { PageHeader } from "../../components/ui/PageHeader";
import { useDeviceStore } from "../../store/deviceStore";
import { useMotionStore } from "../../store/motionStore";
import { useThemeStore, type ThemePreference } from "../../store/themeStore";

const THEME_OPTIONS: { value: ThemePreference; label: string }[] = [
  { value: "light", label: "Claro" },
  { value: "dark", label: "Escuro" },
  { value: "auto", label: "Automático" },
];

function SettingRow({
  title,
  description,
  children,
}: {
  title: string;
  description: string;
  children: React.ReactNode;
}) {
  return (
    <div className="flex items-center justify-between border-b border-border px-5 py-4 last:border-b-0">
      <div className="pr-6">
        <div className="text-sm font-medium text-primary">{title}</div>
        <div className="mt-0.5 text-xs text-secondary">{description}</div>
      </div>
      {children}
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

export function SettingsPage() {
  const { preference, setPreference } = useThemeStore();
  const { reducedMotion, setReducedMotion } = useMotionStore();
  const [autostart, setAutostart] = useState<boolean | null>(null);

  const settings = useDeviceStore((s) => s.settings);
  const refreshSettings = useDeviceStore((s) => s.refreshSettings);
  const updateBatteryThresholds = useDeviceStore((s) => s.updateBatteryThresholds);
  const setWidgetEnabled = useDeviceStore((s) => s.setWidgetEnabled);
  const setStartMinimized = useDeviceStore((s) => s.setStartMinimized);
  const [lowInput, setLowInput] = useState("20");
  const [criticalInput, setCriticalInput] = useState("10");
  const [thresholdError, setThresholdError] = useState<string | null>(null);

  useEffect(() => {
    isEnabled()
      .then(setAutostart)
      .catch(() => setAutostart(null));
  }, []);

  useEffect(() => {
    refreshSettings();
  }, [refreshSettings]);

  useEffect(() => {
    if (settings) {
      setLowInput(String(settings.batteryLowThreshold));
      setCriticalInput(String(settings.batteryCriticalThreshold));
    }
  }, [settings]);

  async function saveThresholds(low: string, critical: string) {
    const lowNum = Number(low);
    const criticalNum = Number(critical);
    if (!Number.isInteger(lowNum) || !Number.isInteger(criticalNum)) {
      setThresholdError("Os limites devem ser números inteiros.");
      return;
    }
    try {
      await updateBatteryThresholds(lowNum, criticalNum);
      setThresholdError(null);
    } catch (err) {
      setThresholdError(String(err));
    }
  }

  async function toggleAutostart(next: boolean) {
    try {
      if (next) {
        await enable();
      } else {
        await disable();
      }
      setAutostart(next);
    } catch {
      // Leave the switch at its previous value if the OS call fails.
    }
  }

  return (
    <div>
      <PageHeader title="Configurações" description="Preferências gerais da aplicação." />

      <div className="p-5">
        <h2 className="mb-2 px-1 text-sm font-medium text-tertiary">Aparência</h2>
        <div className="rounded-lg border border-border bg-surface">
          <SettingRow title="Tema" description="Claro, escuro ou seguir o sistema operacional.">
            <div className="flex overflow-hidden rounded-md border border-border">
              {THEME_OPTIONS.map((opt) => (
                <button
                  key={opt.value}
                  type="button"
                  onClick={() => setPreference(opt.value)}
                  className={`px-3 py-1.5 text-xs font-medium transition-colors duration-100 ${
                    preference === opt.value
                      ? "bg-accent text-on-accent"
                      : "bg-transparent text-secondary hover:bg-surface-hover"
                  }`}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </SettingRow>
          <SettingRow title="Reduzir movimento" description="Desativa transições e animações não essenciais.">
            <Switch checked={reducedMotion} onChange={setReducedMotion} />
          </SettingRow>
        </div>

        <h2 className="mb-2 mt-6 px-1 text-sm font-medium text-tertiary">Bateria</h2>
        <div className="rounded-lg border border-border bg-surface">
          <SettingRow
            title="Limite de bateria fraca"
            description="Dispara a notificação de 'bateria fraca' quando o nível cair a este valor ou abaixo."
          >
            <div className="flex items-center gap-1">
              <input
                type="number"
                min={1}
                max={99}
                value={lowInput}
                onChange={(e) => setLowInput(e.target.value)}
                onBlur={() => saveThresholds(lowInput, criticalInput)}
                className="w-16 rounded-md border border-border bg-bg px-2 py-1 text-right text-sm tabular-nums text-primary"
              />
              <span className="text-xs text-tertiary">%</span>
            </div>
          </SettingRow>
          <SettingRow
            title="Limite de bateria crítica"
            description="Dispara a notificação de 'bateria crítica' quando o nível cair a este valor ou abaixo. Deve ser menor que o limite de bateria fraca."
          >
            <div className="flex items-center gap-1">
              <input
                type="number"
                min={1}
                max={99}
                value={criticalInput}
                onChange={(e) => setCriticalInput(e.target.value)}
                onBlur={() => saveThresholds(lowInput, criticalInput)}
                className="w-16 rounded-md border border-border bg-bg px-2 py-1 text-right text-sm tabular-nums text-primary"
              />
              <span className="text-xs text-tertiary">%</span>
            </div>
          </SettingRow>
          {thresholdError && (
            <div className="border-t border-border px-5 py-2 text-xs text-danger">{thresholdError}</div>
          )}
        </div>

        <h2 className="mb-2 mt-6 px-1 text-sm font-medium text-tertiary">Bandeja e widget</h2>
        <div className="rounded-lg border border-border bg-surface">
          <SettingRow
            title="Widget flutuante (experimental)"
            description="Um pequeno painel sempre visível com a porcentagem de bateria, independente do ícone da bandeja. Posição padrão: canto inferior direito; arraste para mover (a posição não é salva entre reinícios nesta versão)."
          >
            <Switch checked={settings?.widgetEnabled ?? false} onChange={setWidgetEnabled} />
          </SettingRow>
        </div>
        <p className="mt-2 px-1 text-xs text-tertiary">
          O ícone da bandeja já mostra a porcentagem de bateria como dígitos no próprio ícone — não é possível, com a
          API que o Windows dá a aplicativos de terceiros, colocar um texto sempre visível do lado do ícone (isso é
          um recurso exclusivo dos ícones nativos do sistema, como o de bateria/Wi-Fi/volume). Ver TESTING.md.
        </p>

        <h2 className="mb-2 mt-6 px-1 text-sm font-medium text-tertiary">Sistema</h2>
        <div className="rounded-lg border border-border bg-surface">
          <SettingRow
            title="Iniciar com o Windows"
            description="Registra o Vetra para iniciar automaticamente no login (via Agendador de Tarefas do Windows)."
          >
            <Switch checked={autostart ?? false} onChange={toggleAutostart} />
          </SettingRow>
          <SettingRow
            title="Iniciar minimizado"
            description="A janela principal começa escondida ao abrir (útil junto com 'Iniciar com o Windows'). Abra pelo menu da bandeja quando precisar."
          >
            <Switch checked={settings?.startMinimized ?? false} onChange={setStartMinimized} />
          </SettingRow>
        </div>
      </div>
    </div>
  );
}
