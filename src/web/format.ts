import { useTranslation } from "react-i18next";

/** Numbers as the language of the page writes them. */
export function useNumber() {
  const { i18n } = useTranslation();
  const format = new Intl.NumberFormat(i18n.language);
  return (value: number) => format.format(value);
}
