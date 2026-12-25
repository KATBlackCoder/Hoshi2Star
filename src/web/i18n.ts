import { createInstance } from "i18next";
import { initReactI18next } from "react-i18next";
import en from "./locales/en.json";
import fr from "./locales/fr.json";

/** The texts of the page, apart from the ones of the app. The reasons and the
 * refusals come from the server, which says them like the terminal. */
export function createI18n(language: string) {
  const i18n = createInstance();
  void i18n.use(initReactI18next).init({
    resources: { en: { translation: en }, fr: { translation: fr } },
    lng: language,
    fallbackLng: "en",
    // React writes every text as text.
    interpolation: { escapeValue: false },
  });
  return i18n;
}
