import { invoke } from "@tauri-apps/api/core";
import type { IConsole, LogLevel, LogProvider } from "../../types/log";

export const tauriLogProvider: LogProvider = {
  async openLogFile(): Promise<IConsole> {
    const { path } = await invoke<{ path: string }>("open_log_file");
    const write = (level: LogLevel, message: string) =>
      invoke<void>("write_log", { level, message });

    return {
      path,
      note: (message) => write("note", message),
      warn: (message) => write("warn", message),
      error: (message) => write("error", message),
      fatal: (message) => write("fatal", message),
    };
  },
};
