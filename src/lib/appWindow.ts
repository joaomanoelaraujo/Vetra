import { getCurrentWindow } from "@tauri-apps/api/window";

export const appWindow = getCurrentWindow();

export async function minimizeWindow() {
  await appWindow.minimize();
}

export async function toggleMaximizeWindow() {
  await appWindow.toggleMaximize();
}

export async function closeWindow() {
  await appWindow.close();
}
