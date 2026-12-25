import { useEffect, useState } from "react";

/** The theme of the settings, that the page can change for itself only. */
export function useTheme(setting: string) {
  const [dark, setDark] = useState(() =>
    setting === "system"
      ? (window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? true)
      : setting !== "light",
  );
  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
    // The bars and the lists of the browser follow.
    document.documentElement.style.colorScheme = dark ? "dark" : "light";
  }, [dark]);
  return { dark, toggle: () => setDark(!dark) };
}
