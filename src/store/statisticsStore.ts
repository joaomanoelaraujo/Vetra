import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";
import { persist } from "zustand/middleware";

import type { RawInputSnapshot } from "../lib/types";

export const BUTTON_NAMES: Record<number, string> = {
  0: "Esquerdo",
  1: "Meio",
  2: "Direito",
  3: "Voltar",
  4: "Avançar",
};

interface StatisticsState {
  /** Opt-in, webview-scoped counter — off by default. See the warning copy
   * on the Statistics page for exactly what "local" means here (see module
   * doc below). Kept alongside the Raw Input counters (below) rather than
   * replaced by them: this one works without any native listener and is
   * useful as a cross-check. */
  enabled: boolean;
  clicksByButton: Record<number, number>;
  scrollTicks: number;
  distancePx: number;
  activeSeconds: number;
  since: number;
  setEnabled: (v: boolean) => void;
  reset: () => void;

  /** Windows Raw Input counters (see raw_input.rs) — system-wide, specific
   * to the Attack Shark X11, survives the main window being closed. Opt-in,
   * off by default; mirrors the persisted backend setting. */
  rawInputEnabled: boolean;
  rawInputSnapshot: RawInputSnapshot | null;
  rawInputError: string | null;
  refreshRawInputEnabled: () => Promise<void>;
  setRawInputEnabled: (enabled: boolean) => Promise<void>;
  refreshRawInputSnapshot: () => Promise<void>;
  resetRawInputStats: () => Promise<void>;
}

export const useStatisticsStore = create<StatisticsState>()(
  persist(
    (set, get) => ({
      enabled: false,
      clicksByButton: {},
      scrollTicks: 0,
      distancePx: 0,
      activeSeconds: 0,
      since: Date.now(),
      setEnabled: (v) => set({ enabled: v, since: v ? Date.now() : Date.now() }),
      reset: () => set({ clicksByButton: {}, scrollTicks: 0, distancePx: 0, activeSeconds: 0, since: Date.now() }),

      rawInputEnabled: false,
      rawInputSnapshot: null,
      rawInputError: null,
      refreshRawInputEnabled: async () => {
        try {
          const settings = await invoke<{ rawInputEnabled: boolean }>("get_settings");
          set({ rawInputEnabled: settings.rawInputEnabled });
        } catch {
          // Best-effort — the page shows its own error state via rawInputError.
        }
      },
      setRawInputEnabled: async (enabled: boolean) => {
        try {
          await invoke("set_raw_input_enabled", { enabled });
          set({ rawInputEnabled: enabled, rawInputError: null });
          if (enabled) await get().refreshRawInputSnapshot();
        } catch (err) {
          set({ rawInputError: String(err) });
        }
      },
      refreshRawInputSnapshot: async () => {
        try {
          const rawInputSnapshot = await invoke<RawInputSnapshot>("get_raw_input_snapshot");
          set({ rawInputSnapshot });
        } catch {
          // Best-effort — polled on an interval, a single miss is fine.
        }
      },
      resetRawInputStats: async () => {
        await invoke("reset_raw_input_stats");
        await get().refreshRawInputSnapshot();
      },
    }),
    {
      name: "vetra-statistics",
      // Raw Input state is backend-owned (persisted in settings.json,
      // polled fresh) — never persist a stale local copy of it alongside
      // the webview counters in localStorage.
      partialize: (s) => ({
        enabled: s.enabled,
        clicksByButton: s.clicksByButton,
        scrollTicks: s.scrollTicks,
        distancePx: s.distancePx,
        activeSeconds: s.activeSeconds,
        since: s.since,
      }),
    },
  ),
);

/// Module-scope listeners, matching the pattern `deviceStore.ts` uses for its
/// `device-state-changed` subscription: set up once, gated by `enabled`, so
/// no page needs to mount/unmount them. Deliberately window-scoped, not a
/// system-wide input hook — counted only while the Vetra window itself has
/// focus, which this project's own honesty-about-limitations standard (see
/// TESTING.md) requires stating up front, not just in a footnote.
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

/// Polls the backend Raw Input snapshot once a second while enabled — this
/// is the system-wide counter, so it keeps going even if no page is open to
/// read it; polling just refreshes what the UI shows.
setInterval(() => {
  if (useStatisticsStore.getState().rawInputEnabled) {
    useStatisticsStore.getState().refreshRawInputSnapshot();
  }
}, 1000);
