import { create } from "zustand";
import { persist } from "zustand/middleware";

export const BUTTON_NAMES: Record<number, string> = {
  0: "Esquerdo",
  1: "Meio",
  2: "Direito",
  3: "Voltar",
  4: "Avançar",
};

interface StatisticsState {
  /** Opt-in — off by default. See the warning copy on the Statistics page
   * for exactly what "local" means here (see module doc below). */
  enabled: boolean;
  clicksByButton: Record<number, number>;
  scrollTicks: number;
  distancePx: number;
  activeSeconds: number;
  since: number;
  setEnabled: (v: boolean) => void;
  reset: () => void;
}

export const useStatisticsStore = create<StatisticsState>()(
  persist(
    (set) => ({
      enabled: false,
      clicksByButton: {},
      scrollTicks: 0,
      distancePx: 0,
      activeSeconds: 0,
      since: Date.now(),
      setEnabled: (v) => set({ enabled: v, since: v ? Date.now() : Date.now() }),
      reset: () => set({ clicksByButton: {}, scrollTicks: 0, distancePx: 0, activeSeconds: 0, since: Date.now() }),
    }),
    { name: "vetra-statistics" },
  ),
);

/// Module-scope listeners, matching the pattern `deviceStore.ts` uses for its
/// `device-state-changed` subscription: set up once, gated by `enabled`, so
/// no page needs to mount/unmount them. Deliberately window-scoped, not a
/// system-wide input hook — counted only while the Vetra window itself has
/// focus, which this project's own honesty-about-limitations standard (see
/// TESTING.md) requires stating up front, not just in a footnote: a global
/// per-OS hook is future work, not something quietly approximated here.
let lastMove: { x: number; y: number } | null = null;

window.addEventListener("mousedown", (e) => {
  if (!useStatisticsStore.getState().enabled) return;
  useStatisticsStore.setState((s) => ({
    clicksByButton: { ...s.clicksByButton, [e.button]: (s.clicksByButton[e.button] ?? 0) + 1 },
  }));
});

window.addEventListener("wheel", () => {
  if (!useStatisticsStore.getState().enabled) return;
  useStatisticsStore.setState((s) => ({ scrollTicks: s.scrollTicks + 1 }));
});

window.addEventListener("mousemove", (e) => {
  if (!useStatisticsStore.getState().enabled) {
    lastMove = null;
    return;
  }
  if (lastMove) {
    const dx = e.screenX - lastMove.x;
    const dy = e.screenY - lastMove.y;
    const dist = Math.sqrt(dx * dx + dy * dy);
    if (dist > 0 && dist < 2000) {
      useStatisticsStore.setState((s) => ({ distancePx: s.distancePx + dist }));
    }
  }
  lastMove = { x: e.screenX, y: e.screenY };
});

setInterval(() => {
  if (useStatisticsStore.getState().enabled && document.hasFocus()) {
    useStatisticsStore.setState((s) => ({ activeSeconds: s.activeSeconds + 1 }));
  }
}, 1000);
