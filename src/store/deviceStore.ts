import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";

import type { AppSettings, BatteryHistorySummary, DeviceInfo, DeviceState } from "../lib/types";

interface DeviceStoreState {
  devices: DeviceInfo[];
  loading: boolean;
  error: string | null;
  /** Live state of the currently connected/recognized device, if any. */
  liveState: DeviceState | null;
  settings: AppSettings | null;
  batteryHistory: BatteryHistorySummary | null;
  refresh: () => Promise<void>;
  refreshLiveState: () => Promise<void>;
  setPollingRate: (hz: number) => Promise<void>;
  setDpiStage: (dpi: number, stage?: number) => Promise<void>;
  refreshSettings: () => Promise<void>;
  updateBatteryThresholds: (low: number, critical: number) => Promise<void>;
  setWidgetEnabled: (enabled: boolean) => Promise<void>;
  setStartMinimized: (enabled: boolean) => Promise<void>;
  refreshBatteryHistory: () => Promise<void>;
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
  settings: null,
  batteryHistory: null,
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
  setDpiStage: async (dpi: number, stage = 0) => {
    await invoke("set_dpi_stage", { stage, dpi });
  },
  refreshSettings: async () => {
    try {
      const settings = await invoke<AppSettings>("get_settings");
      set({ settings });
    } catch {
      // Best-effort — SettingsPage shows its own error state.
    }
  },
  updateBatteryThresholds: async (low: number, critical: number) => {
    const settings = await invoke<AppSettings>("update_battery_thresholds", { low, critical });
    set({ settings });
  },
  setWidgetEnabled: async (enabled: boolean) => {
    await invoke("set_widget_enabled", { enabled });
    set((s) => (s.settings ? { settings: { ...s.settings, widgetEnabled: enabled } } : s));
  },
  setStartMinimized: async (enabled: boolean) => {
    await invoke("set_start_minimized", { enabled });
    set((s) => (s.settings ? { settings: { ...s.settings, startMinimized: enabled } } : s));
  },
  refreshBatteryHistory: async () => {
    try {
      const batteryHistory = await invoke<BatteryHistorySummary>("get_battery_history");
      set({ batteryHistory });
    } catch {
      // Best-effort — PowerPage shows its own "unavailable" copy.
    }
  },
}));

/** Backend pushes this once per parsed Events-interface report — far less
 * wasteful than polling, and the frontend only re-reads state on an actual
 * change instead of on a timer. */
listen<DeviceState>("device-state-changed", (event) => {
  useDeviceStore.setState({ liveState: event.payload });
});
