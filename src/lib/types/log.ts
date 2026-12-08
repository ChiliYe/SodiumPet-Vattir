export type LogLevel = "note" | "warn" | "error" | "fatal";

export interface IConsole {
  path: string;
  note(message: string): Promise<void>;
  warn(message: string): Promise<void>;
  error(message: string): Promise<void>;
  fatal(message: string): Promise<void>;
}

export interface LogProvider {
  openLogFile(): Promise<IConsole>;
}
