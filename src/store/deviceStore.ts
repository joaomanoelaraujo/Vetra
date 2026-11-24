import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";

import type { DeviceInfo } from "../lib/types";

interface DeviceState {
  devices: DeviceInfo[];
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
}

/** The first recognized (connectionState === "connected") device, if any. */
export function activeDevice(devices: DeviceInfo[]): DeviceInfo | null {
  return devices.find((d) => d.connectionState === "connected") ?? null;
}

export const useDeviceStore = create<DeviceState>((set) => ({
  devices: [],
  loading: false,
  error: null,
  refresh: async () => {
    set({ loading: true, error: null });
    try {
      const devices = await invoke<DeviceInfo[]>("list_hid_devices");
      set({ devices, loading: false });
    } catch (err) {
      set({ error: String(err), loading: false });
    }
  },
}));
