export { default, getInjections, runInjections } from "./injections";
export { default as i18n } from "./i18n";
export type {
  I18n,
  I18nCustomSchema,
  Locale,
  LocaleMessages,
  LocaleTranslationSchema,
  PartialTranslationSchema,
  TranslationArgs,
  TranslationKey,
  TranslationNamespace,
  TranslationParams,
  TranslationSchema,
  TranslationValue,
} from "./types/i18n";
export { supportedLanguages, supportedNamespaces } from "./types/i18n";
export {
  logError,
  logFatal,
  logNote,
  logWarn,
  openLogFile,
  registerLogProvider,
} from "./log";
export { registerDefaultLogProvider } from "./log/register-default";
export { installDesktopApi } from "./desktop";
export {
  ensureResources,
  readBundledResource,
  resolveDataPath,
  resolveDataUrl,
  resolveSkinPath,
  resolveSkinUrl,
} from "./resources";
export type { Injection, InjectionContext, LoadedInjection } from "./types/injection";
export type { IConsole, LogLevel, LogProvider } from "./types/log";
