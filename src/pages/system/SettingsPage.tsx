import { PageHeader } from "../../components/ui/PageHeader";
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

        <h2 className="mb-2 mt-6 px-1 text-sm font-medium text-tertiary">Sistema</h2>
        <div className="rounded-lg border border-border bg-surface">
          <SettingRow
            title="Iniciar com o Windows"
            description="Ainda não implementado — chega na Fase 11 (segurança e empacotamento)."
          >
            <Switch checked={false} onChange={() => {}} />
          </SettingRow>
          <SettingRow
            title="Iniciar minimizado"
            description="Ainda não implementado — chega na Fase 11."
          >
            <Switch checked={false} onChange={() => {}} />
          </SettingRow>
        </div>
      </div>
    </div>
  );
}
