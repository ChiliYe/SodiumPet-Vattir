import type defaultMessages from "../../../resources/i18n/zh-CN/common";

export const supportedLanguages = ["en-US", "zh-CN"] as const;
export const supportedNamespaces = ["common"] as const;
export type Locale = (typeof supportedLanguages)[number];
export type TranslationNamespace = (typeof supportedNamespaces)[number];
export type TranslationValue = string | { [key: string]: TranslationValue };
export type LocaleMessages = Record<string, TranslationValue>;

export interface I18nCustomSchema {}

export type TranslationSchema = typeof defaultMessages & I18nCustomSchema;

type WidenTranslation<T> = T extends string
  ? string
  : T extends object
    ? { [Key in keyof T]: WidenTranslation<T[Key]> }
    : T;

export type LocaleTranslationSchema = WidenTranslation<TranslationSchema>;

type DeepPartial<T> = T extends object
  ? { [Key in keyof T]?: DeepPartial<T[Key]> }
  : T;

export type PartialTranslationSchema = DeepPartial<LocaleTranslationSchema>;

type StringKey<T> = {
  [K in keyof T & string]: T[K] extends string
    ? K
    : T[K] extends Record<string, unknown>
      ? `${K}.${StringKey<T[K]>}`
      : never;
}[keyof T & string];

export type TranslationKey = StringKey<TranslationSchema>;
export type TranslationParams = Record<string, string | number>;

type ValueAtKey<T, K extends string> = K extends `${infer Head}.${infer Tail}`
  ? Head extends keyof T
    ? ValueAtKey<T[Head], Tail>
    : never
  : K extends keyof T
    ? T[K]
    : never;

type PlaceholderNames<T> = T extends string
  ? T extends `${string}{{${infer Name}}}${infer Rest}`
    ? Name | PlaceholderNames<Rest>
    : never
  : never;

export type TranslationArgs<K extends TranslationKey> =
  PlaceholderNames<ValueAtKey<TranslationSchema, K>> extends never
    ? [params?: TranslationParams]
    : [params: Record<PlaceholderNames<ValueAtKey<TranslationSchema, K>>, string | number>];

export interface I18n {
  readonly locale: Locale;
  readonly locales: readonly Locale[];
  readonly ready: Promise<void>;
  init(locale?: Locale): Promise<void>;
  changeLocale(locale: Locale): Promise<void>;
  t<K extends TranslationKey>(
    namespace: TranslationNamespace,
    key: K,
    ...args: TranslationArgs<K>
  ): string;
}

export function isSupportedLanguage(language: string | null): language is Locale {
  return supportedLanguages.some((supportedLanguage) => supportedLanguage === language);
}
