import type { LocaleTranslationSchema } from "../../../src/lib/types/i18n";

const messages = {
  app: {
    title: "Vattir",
    welcome: "Welcome, {{name}}",
    description: "A desktop application framework built on Tauri",
  },
  common: {
    loading: "Loading...",
  },
} satisfies LocaleTranslationSchema;

export default messages;
