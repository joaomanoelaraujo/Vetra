import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";

import type { Profile } from "../lib/types";

interface ProfileInput {
  name: string;
  dpi: number | null;
  pollingRateHz: number | null;
  linkedExecutable: string | null;
}

interface ProfilesStoreState {
  profiles: Profile[];
  automationEnabled: boolean;
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
  createProfile: (input: ProfileInput) => Promise<void>;
  updateProfile: (id: string, input: ProfileInput) => Promise<void>;
  deleteProfile: (id: string) => Promise<void>;
  applyProfile: (id: string) => Promise<void>;
  refreshAutomationEnabled: () => Promise<void>;
  setAutomationEnabled: (enabled: boolean) => Promise<void>;
}

export const useProfilesStore = create<ProfilesStoreState>((set, get) => ({
  profiles: [],
  automationEnabled: false,
  loading: false,
  error: null,
  refresh: async () => {
    set({ loading: true, error: null });
    try {
      const profiles = await invoke<Profile[]>("list_profiles");
      set({ profiles, loading: false });
    } catch (err) {
      set({ error: String(err), loading: false });
    }
  },
  createProfile: async (input) => {
    await invoke<Profile>("create_profile", { ...input });
    await get().refresh();
  },
  updateProfile: async (id, input) => {
    await invoke<Profile>("update_profile", { id, ...input });
    await get().refresh();
  },
  deleteProfile: async (id) => {
    await invoke("delete_profile", { id });
    await get().refresh();
  },
  applyProfile: async (id) => {
    await invoke("apply_profile", { id });
  },
  refreshAutomationEnabled: async () => {
    try {
      const automationEnabled = await invoke<boolean>("get_automation_enabled");
      set({ automationEnabled });
    } catch {
      // Best-effort — Automações shows its own error state.
    }
  },
  setAutomationEnabled: async (enabled) => {
    await invoke("set_automation_enabled", { enabled });
    set({ automationEnabled: enabled });
  },
}));
