import type { IConsole, LogProvider } from "../types/log";

let logProvider: LogProvider | undefined;

export function registerLogProvider(provider: LogProvider): void {
  logProvider = provider;
}

export async function openLogFile(): Promise<IConsole> {
  if (!logProvider) {
    throw new Error("No log provider has been registered.");
  }
  return logProvider.openLogFile();
}
