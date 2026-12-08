import type { IConsole, LogProvider } from "../../types/log";

export const webLogProvider: LogProvider = {
  async openLogFile(): Promise<IConsole> {
    return {
      path: "",
      note: async (message) => console.info(message),
      warn: async (message) => console.warn(message),
      error: async (message) => console.error(message),
      fatal: async (message) => {
        console.error(`FATAL: ${message}`);
        window.location.replace("about:blank");
      },
    };
  },
};
