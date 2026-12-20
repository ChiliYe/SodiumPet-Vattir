import type {
  I18n,
  Locale,
  LocaleMessages,
  LocaleTranslationSchema,
  TranslationArgs,
  TranslationKey,
  TranslationNamespace,
  TranslationParams,
  TranslationValue,
} from "../types/i18n";
import {
  isSupportedLanguage,
  supportedLanguages,
  supportedNamespaces,
} from "../types/i18n";
import { logWarn } from "../log";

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
} from "../types/i18n";

type LocaleLoaderMap = Record<string, () => Promise<LocaleMessages>>;
type NamespacedMessages = Partial<Record<TranslationNamespace, LocaleMessages>>;

interface LocaleModule {
  locale: Locale;
  namespace: TranslationNamespace;
  load: () => Promise<LocaleMessages>;
}

const resourceLoaders = import.meta.glob<LocaleMessages>("../../../resources/i18n/**/*.ts", {
  import: "default",
});

const publicInjectionLoaders = import.meta.glob<LocaleMessages>(
  "../../../inject/public/i18n/**/*.ts",
  { import: "default" },
);

const privateInjectionLoaders = import.meta.glob<LocaleMessages>(
  "../../../inject/private/i18n/**/*.ts",
  { import: "default" },
);

const DEFAULT_LOCALE: Locale = "zh-CN";

function localeModule(path: string, load: () => Promise<LocaleMessages>): LocaleModule {
  const segments = path.split("/");
  const i18nIndex = segments.lastIndexOf("i18n");
  const rawLocale = segments[i18nIndex + 1];
  const namespace = segments.slice(i18nIndex + 2).join("/").replace(/\.ts$/, "");
  if (!rawLocale || !isSupportedLanguage(rawLocale) || !namespace || !path.endsWith(".ts")) {
    throw new Error(`Invalid locale module path: ${path}`);
  }
  if (!supportedNamespaces.includes(namespace as TranslationNamespace)) {
    throw new Error(`Unsupported i18n namespace "${namespace}" in ${path}`);
  }
  const locale: Locale = rawLocale;
  return { locale, namespace: namespace as TranslationNamespace, load };
}

function modulesForLocale(loaders: LocaleLoaderMap, locale: Locale): LocaleModule[] {
  return Object.entries(loaders)
    .map(([path, load]) => localeModule(path, load))
    .filter((module) => module.locale === locale)
    .sort(
      (left, right) =>
        left.namespace.localeCompare(right.namespace) ||
        left.locale.localeCompare(right.locale),
    );
}

function mergeMessages(
  base: LocaleMessages,
  extension: LocaleMessages,
): LocaleMessages {
  const result: LocaleMessages = { ...base };
  for (const [key, value] of Object.entries(extension)) {
    const previous = result[key];
    if (
      previous &&
      typeof previous === "object" &&
      !Array.isArray(previous) &&
      typeof value === "object" &&
      value !== null &&
      !Array.isArray(value)
    ) {
      result[key] = mergeMessages(previous, value as LocaleMessages);
    } else {
      result[key] = value;
    }
  }
  return result;
}

function lookup(messages: LocaleMessages, key: TranslationKey): string | undefined {
  let value: TranslationValue | undefined = messages;
  for (const segment of key.split(".")) {
    if (!value || typeof value !== "object") return undefined;
    value = value[segment];
  }
  return typeof value === "string" ? value : undefined;
}

function interpolate(message: string, params?: TranslationParams): string {
  if (!params) return message;
  return message.replace(/\{\{(\w+)\}\}/g, (placeholder, key: string) =>
    Object.prototype.hasOwnProperty.call(params, key) ? String(params[key]) : placeholder,
  );
}

class I18nManager implements I18n {
  private currentLocale = DEFAULT_LOCALE;
  private currentMessages: NamespacedMessages = {};
  private loadSequence = 0;
  readonly ready: Promise<void>;

  constructor() {
    this.ready = this.changeLocale(getInitialLanguage());
  }

  get locale(): Locale {
    return this.currentLocale;
  }

  get locales(): readonly Locale[] {
    return supportedLanguages.filter((locale) => modulesForLocale(resourceLoaders, locale).length > 0);
  }

  init(locale?: Locale): Promise<void> {
    return locale ? this.changeLocale(locale) : this.ready;
  }

  async changeLocale(locale: Locale): Promise<void> {
    if (!isSupportedLanguage(locale)) {
      throw new Error(`Unsupported language: ${locale}`);
    }

    const resourceModules = modulesForLocale(resourceLoaders, locale);
    if (resourceModules.length === 0) {
      throw new Error(`Locale "${locale}" is not defined in resources/i18n.`);
    }

    const sequence = ++this.loadSequence;
    const messages: NamespacedMessages = {};
    for (const module of resourceModules) {
      messages[module.namespace] = mergeMessages({}, await module.load());
    }

    for (const loaders of [publicInjectionLoaders, privateInjectionLoaders]) {
      for (const module of modulesForLocale(loaders, locale)) {
        messages[module.namespace] = mergeMessages(
          messages[module.namespace] ?? {},
          await module.load(),
        );
      }
    }

    if (sequence !== this.loadSequence) return;
    this.currentMessages = messages;
    this.currentLocale = locale;
    if (typeof document !== "undefined") document.documentElement.lang = locale;
    try {
      if (typeof localStorage !== "undefined") {
        localStorage.setItem("vattir-language", locale);
      }
    } catch (error) {
      void logWarn(`Could not persist the selected language: ${String(error)}`);
    }
  }

  t<K extends TranslationKey>(
    namespace: TranslationNamespace,
    key: K,
    ...args: TranslationArgs<K>
  ): string {
    const [params] = args;
    const namespaceMessages = this.currentMessages[namespace];
    if (!namespaceMessages) return key;
    const message = lookup(namespaceMessages, key);
    return message === undefined ? key : interpolate(message, params);
  }
}

const i18n = new I18nManager();

export default i18n;

function getInitialLanguage(): Locale {
  try {
    if (typeof localStorage !== "undefined") {
      const savedLanguage = localStorage.getItem("vattir-language");
      if (isSupportedLanguage(savedLanguage)) return savedLanguage;
    }
  } catch (error) {
    void logWarn(`Could not read the saved language: ${String(error)}`);
  }

  if (typeof navigator !== "undefined" && navigator.language.toLowerCase().startsWith("zh")) {
    return "zh-CN";
  }
  return DEFAULT_LOCALE;
}
