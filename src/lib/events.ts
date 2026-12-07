import type { EventCallback } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Only events for this window: a global `listen` also gets the copies Rust sends to the other UI windows.
export const listen = <T>(event: string, handler: EventCallback<T>) =>
  getCurrentWebviewWindow().listen<T>(event, handler);
