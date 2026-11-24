import { create } from "zustand";

export type ThemePreference = "light" | "dark" | "auto";

const STORAGE_KEY = "vetra.theme";

function applyTheme(pref: ThemePreference) {
  const root = document.documentElement;
  if (pref === "auto") {
    root.removeAttribute("data-theme");
  } else {
    root.setAttribute("data-theme", pref);
  }
}

function readStored(): ThemePreference {
  const stored = localStorage.getItem(STORAGE_KEY);
  return stored === "light" || stored === "dark" || stored === "auto" ? stored : "auto";
}

interface ThemeState {
  preference: ThemePreference;
  setPreference: (pref: ThemePreference) => void;
}

const initial = readStored();
applyTheme(initial);

export const useThemeStore = create<ThemeState>((set) => ({
  preference: initial,
  setPreference: (pref) => {
    localStorage.setItem(STORAGE_KEY, pref);
    applyTheme(pref);
    set({ preference: pref });
  },
}));
