import { motion, AnimatePresence } from "motion/react";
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
  Search,
  Settings,
  Stethoscope,
  Workflow,
  Zap,
  type LucideIcon,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";

import { useMotionStore } from "../../store/motionStore";

interface Command {
  id: string;
  label: string;
  group: string;
  to: string;
  icon: LucideIcon;
}

const COMMANDS: Command[] = [
  { id: "overview", label: "Visão geral", group: "Dispositivo", to: "/", icon: LayoutDashboard },
  { id: "performance", label: "Desempenho", group: "Dispositivo", to: "/desempenho", icon: Gauge },
  { id: "buttons", label: "Botões", group: "Dispositivo", to: "/botoes", icon: MousePointerClick },
  { id: "lighting", label: "Iluminação", group: "Dispositivo", to: "/iluminacao", icon: Lightbulb },
  { id: "macros", label: "Macros", group: "Dispositivo", to: "/macros", icon: Workflow },
  { id: "power", label: "Energia", group: "Dispositivo", to: "/energia", icon: BatteryCharging },
  { id: "profiles", label: "Perfis", group: "Personalização", to: "/perfis", icon: Layers },
  { id: "automations", label: "Automações", group: "Personalização", to: "/automacoes", icon: Zap },
  { id: "diagnostics", label: "Diagnóstico", group: "Ferramentas", to: "/diagnostico", icon: Stethoscope },
  { id: "stats", label: "Estatísticas", group: "Ferramentas", to: "/estatisticas", icon: BarChart3 },
  { id: "settings", label: "Configurações", group: "Sistema", to: "/configuracoes", icon: Settings },
  { id: "updates", label: "Atualizações", group: "Sistema", to: "/atualizacoes", icon: Download },
  { id: "about", label: "Sobre", group: "Sistema", to: "/sobre", icon: Info },
];

export function CommandPalette() {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [activeIndex, setActiveIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const navigate = useNavigate();
  const reducedMotion = useMotionStore((s) => s.reducedMotion);

  const results = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return COMMANDS;
    return COMMANDS.filter((c) => c.label.toLowerCase().includes(q) || c.group.toLowerCase().includes(q));
  }, [query]);

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setOpen((v) => !v);
      } else if (e.key === "Escape" && open) {
        setOpen(false);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open]);

  useEffect(() => {
    if (open) {
      setQuery("");
      setActiveIndex(0);
      requestAnimationFrame(() => inputRef.current?.focus());
    }
  }, [open]);

  useEffect(() => {
    setActiveIndex(0);
  }, [query]);

  function commit(cmd: Command) {
    navigate(cmd.to);
    setOpen(false);
  }

  function onListKeyDown(e: React.KeyboardEvent) {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setActiveIndex((i) => Math.min(i + 1, results.length - 1));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setActiveIndex((i) => Math.max(i - 1, 0));
    } else if (e.key === "Enter") {
      e.preventDefault();
      const cmd = results[activeIndex];
      if (cmd) commit(cmd);
    }
  }

  const transition = reducedMotion ? { duration: 0.001 } : { duration: 0.14, ease: "easeOut" as const };

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          className="fixed inset-0 z-50 flex items-start justify-center bg-black/40 pt-[18vh]"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={transition}
          onClick={() => setOpen(false)}
        >
          <motion.div
            role="dialog"
            aria-label="Paleta de comandos"
            onClick={(e) => e.stopPropagation()}
            onKeyDown={onListKeyDown}
            initial={{ opacity: 0, scale: 0.98, y: -4 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.98, y: -4 }}
            transition={transition}
            className="w-full max-w-[560px] overflow-hidden rounded-lg border border-border bg-surface shadow-[var(--shadow-overlay)]"
          >
            <div className="flex items-center gap-2.5 border-b border-border px-3.5 py-2.5">
              <Search size={15} className="text-tertiary" />
              <input
                ref={inputRef}
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Buscar uma página ou ação…"
                role="combobox"
                aria-expanded="true"
                aria-controls="command-palette-list"
                aria-activedescendant={results[activeIndex] ? `command-palette-option-${results[activeIndex].id}` : undefined}
                className="w-full bg-transparent text-md text-primary placeholder:text-tertiary focus:outline-none"
              />
              <kbd className="rounded border border-border px-1.5 py-0.5 text-xs text-tertiary">Esc</kbd>
            </div>
            <div id="command-palette-list" role="listbox" className="max-h-[320px] overflow-y-auto p-1.5">
              {results.length === 0 && (
                <div className="px-3 py-6 text-center text-sm text-tertiary">Nenhum resultado</div>
              )}
              {results.map((cmd, i) => (
                <button
                  key={cmd.id}
                  id={`command-palette-option-${cmd.id}`}
                  type="button"
                  role="option"
                  aria-selected={i === activeIndex}
                  tabIndex={-1}
                  onMouseEnter={() => setActiveIndex(i)}
                  onClick={() => commit(cmd)}
                  className={`flex w-full items-center gap-2.5 rounded-md px-2.5 py-2 text-left text-md transition-colors duration-100 ${
                    i === activeIndex ? "bg-surface-active text-primary" : "text-secondary"
                  }`}
                >
                  <cmd.icon size={15} className="shrink-0" />
                  <span className="flex-1">{cmd.label}</span>
                  <span className="text-xs text-tertiary">{cmd.group}</span>
                </button>
              ))}
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
