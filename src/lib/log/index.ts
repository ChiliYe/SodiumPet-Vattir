import type { IConsole, LogProvider } from "../types/log";

let logProvider: LogProvider | undefined;
let openedLog: IConsole | undefined;

export function registerLogProvider(provider: LogProvider): void {
  logProvider = provider;
  openedLog = undefined;
}

export async function openLogFile(): Promise<IConsole> {
  if (!logProvider) {
    throw new Error("No log provider has been registered.");
  }
  openedLog ??= await logProvider.openLogFile();
  return openedLog;
}

export async function logNote(message: string): Promise<void> {
  try {
    await (await openLogFile()).note(message);
  } catch {
    // 日志 provider 不可用时，不再回退到浏览器控制台。
  }
}

export async function logWarn(message: string): Promise<void> {
  try {
    await (await openLogFile()).warn(message);
  } catch {
    // 日志 provider 不可用时，不再回退到浏览器控制台。
  }
}

export async function logError(message: string): Promise<void> {
  try {
    await (await openLogFile()).error(message);
  } catch {
    // 日志 provider 不可用时，不再回退到浏览器控制台。
  }
}

export async function logFatal(message: string): Promise<void> {
  try {
    await (await openLogFile()).fatal(message);
  } catch {
    // 日志 provider 不可用时，不再回退到浏览器控制台。
  }
}
