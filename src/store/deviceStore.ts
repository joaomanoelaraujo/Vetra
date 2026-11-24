import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";

import type { DeviceInfo, DeviceState } from "../lib/types";

interface DeviceStoreState {
  devices: DeviceInfo[];
  loading: boolean;
  error: string | null;
  /** Live state of the currently connected/recognized device, if any. */
  liveState: DeviceState | null;
  refresh: () => Promise<void>;
  refreshLiveState: () => Promise<void>;
  setPollingRate: (hz: number) => Promise<void>;
}

/** The first recognized (connectionState === "connected") device, if any. */
export function activeDevice(devices: DeviceInfo[]): DeviceInfo | null {
  return devices.find((d) => d.connectionState === "connected") ?? null;
}

export const useDeviceStore = create<DeviceStoreState>((set) => ({
  devices: [],
  loading: false,
  error: null,
  liveState: null,
  refresh: async () => {
    set({ loading: true, error: null });
    try {
      const devices = await invoke<DeviceInfo[]>("list_hid_devices");
      set({ devices, loading: false });
    } catch (err) {
      set({ error: String(err), loading: false });
    }
  },
  refreshLiveState: async () => {
    try {
      const liveState = await invoke<DeviceState | null>("get_device_state");
      set({ liveState });
    } catch {
      // Live state is best-effort; the Overview/Power pages already show an
      // explicit "unavailable" state when liveState stays null.
    }
  },
  setPollingRate: async (hz: number) => {
    await invoke("set_polling_rate", { hz });
  },
}));

/** Backend pushes this once per parsed Events-interface report — far less
 * wasteful than polling, and the frontend only re-reads state on an actual
 * change instead of on a timer. */
listen<DeviceState>("device-state-changed", (event) => {
  useDeviceStore.setState({ liveState: event.payload });
});
