import { isTauri } from "@tauri-apps/api/core";
import { registerLogProvider } from ".";
import { tauriLogProvider } from "./providers/tauri";
import { webLogProvider } from "./providers/web";

export function registerDefaultLogProvider(): void {
  registerLogProvider(isTauri() ? tauriLogProvider : webLogProvider);
}
