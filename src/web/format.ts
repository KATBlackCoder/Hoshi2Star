import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { StoppedError } from "./api";

/** Numbers as the language of the page writes them. */
export function useNumber() {
  const { i18n } = useTranslation();
  const format = new Intl.NumberFormat(i18n.language);
  return (value: number) => format.format(value);
}

/** What went wrong: the words of the server, or that nobody answers. */
export function useExplain() {
  const { t } = useTranslation();
  return useCallback(
    (error: unknown) => {
      if (error instanceof StoppedError) return t("stopped");
      return error instanceof Error ? error.message : String(error);
    },
    [t],
  );
}
