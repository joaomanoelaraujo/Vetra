import {
  BarChart3,
  BatteryCharging,
  Download,
  Gauge,
  Info,
  LayoutDashboard,
  Layers,
  Lightbulb,
  MousePointerClick,
  Settings,
  Stethoscope,
  Workflow,
  Zap,
  type LucideIcon,
} from "lucide-react";
import { NavLink } from "react-router-dom";

import { useEffect } from "react";
import { useDeviceStore, activeDevice } from "../../store/deviceStore";
import { DeviceStatus } from "./DeviceStatus";

interface NavItem {
  to: string;
  label: string;
  icon: LucideIcon;
}

interface NavSection {
  title: string;
  items: NavItem[];
}

const SECTIONS: NavSection[] = [
  {
    title: "Dispositivo",
    items: [
      { to: "/", label: "Visão geral", icon: LayoutDashboard },
      { to: "/desempenho", label: "Desempenho", icon: Gauge },
      { to: "/botoes", label: "Botões", icon: MousePointerClick },
      { to: "/iluminacao", label: "Iluminação", icon: Lightbulb },
      { to: "/macros", label: "Macros", icon: Workflow },
      { to: "/energia", label: "Energia", icon: BatteryCharging },
    ],
  },
  {
    title: "Personalização",
    items: [
      { to: "/perfis", label: "Perfis", icon: Layers },
      { to: "/automacoes", label: "Automações", icon: Zap },
    ],
  },
  {
    title: "Ferramentas",
    items: [
      { to: "/diagnostico", label: "Diagnóstico", icon: Stethoscope },
      { to: "/estatisticas", label: "Estatísticas", icon: BarChart3 },
    ],
  },
  {
    title: "Sistema",
    items: [
      { to: "/configuracoes", label: "Configurações", icon: Settings },
      { to: "/atualizacoes", label: "Atualizações", icon: Download },
      { to: "/sobre", label: "Sobre", icon: Info },
    ],
  },
];

export function Sidebar() {
  const devices = useDeviceStore((s) => s.devices);
  const liveState = useDeviceStore((s) => s.liveState);
  const refresh = useDeviceStore((s) => s.refresh);
  const refreshLiveState = useDeviceStore((s) => s.refreshLiveState);

  useEffect(() => {
    refresh();
    refreshLiveState();
    // The backend pushes "device-state-changed" on every parsed event, so
    // this is only a safety net for the initial snapshot and for picking up
    // a reconnect the push channel missed — not the primary update path.
    const interval = setInterval(refresh, 4000);
    return () => clearInterval(interval);
  }, [refresh, refreshLiveState]);

  const device = activeDevice(devices);

  return (
    <nav className="flex w-[220px] shrink-0 flex-col border-r border-border bg-sidebar">
      <div className="flex-1 overflow-y-auto px-2 py-3">
        {SECTIONS.map((section) => (
          <div key={section.title} className="mb-4">
            <div className="px-2 pb-1.5 text-xs font-medium uppercase tracking-wide text-tertiary">
              {section.title}
            </div>
            <div className="flex flex-col gap-0.5">
              {section.items.map((item) => (
                <NavLink
                  key={item.to}
                  to={item.to}
                  end={item.to === "/"}
                  className={({ isActive }) =>
                    `flex items-center gap-2.5 rounded-md px-2 py-1.5 text-md transition-colors duration-100 ${
                      isActive
                        ? "bg-surface-active text-primary"
                        : "text-secondary hover:bg-surface-hover hover:text-primary"
                    }`
                  }
                >
                  <item.icon size={15} strokeWidth={2} className="shrink-0" />
                  <span>{item.label}</span>
                </NavLink>
              ))}
            </div>
          </div>
        ))}
      </div>
      <DeviceStatus device={device} liveState={liveState} />
    </nav>
  );
}
