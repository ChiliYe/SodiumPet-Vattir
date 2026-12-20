import type { IConsole, LogProvider } from "../../types/log";

export const webLogProvider: LogProvider = {
  async openLogFile(): Promise<IConsole> {
    const write = (level: "NOTE" | "WARN" | "ERROR" | "FATAL", message: string) => {
      try {
        if (typeof localStorage !== "undefined") {
          const key = "vattir-log";
          const previous = localStorage.getItem(key) ?? "";
          const timestamp = new Date().toISOString();
          const next = `${previous}[${level}] ${timestamp} ${message}\n`.slice(-100000);
          localStorage.setItem(key, next);
        }
      } catch {
        // 浏览器存储不可用时仍保留在 Vattir 日志接口的调用语义内。
      }
    };

    return {
      path: "browser://vattir-log",
      note: async (message) => write("NOTE", message),
      warn: async (message) => write("WARN", message),
      error: async (message) => write("ERROR", message),
      fatal: async (message) => {
        write("FATAL", message);
        window.location.replace("about:blank");
      },
    };
  },
};
