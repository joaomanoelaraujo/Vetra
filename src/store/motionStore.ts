import { create } from "zustand";

const STORAGE_KEY = "vetra.reduced-motion";

function apply(enabled: boolean) {
  if (enabled) {
    document.documentElement.setAttribute("data-reduced-motion", "true");
  } else {
    document.documentElement.removeAttribute("data-reduced-motion");
  }
}

function readStored(): boolean {
  return localStorage.getItem(STORAGE_KEY) === "true";
}

interface MotionState {
  reducedMotion: boolean;
  setReducedMotion: (enabled: boolean) => void;
}

const initial = readStored();
apply(initial);

export const useMotionStore = create<MotionState>((set) => ({
  reducedMotion: initial,
  setReducedMotion: (enabled) => {
    localStorage.setItem(STORAGE_KEY, String(enabled));
    apply(enabled);
    set({ reducedMotion: enabled });
  },
}));
