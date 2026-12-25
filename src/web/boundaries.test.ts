import { describe, expect, it } from "vitest";
import en from "./locales/en.json";
import fr from "./locales/fr.json";

const files = import.meta.glob<string>(
  ["../**/*.{ts,tsx}", "!../**/*.test.*", "!../test/**"],
  { query: "?raw", import: "default", eager: true },
);

/** `from`, as a key of `files`: `./App.tsx`, `../lib/utils.ts`. */
function resolve(from: string, name: string): string | undefined {
  if (!/^(\.|@\/)/.test(name)) return undefined;
  const base = name.startsWith("@/")
    ? `/${name.slice(2)}`
    : new URL(
        name,
        `file://${from.replace(/^\.\.?/, (dots) => (dots === ".." ? "" : "/web"))}`,
      ).pathname;
  const relative = base.startsWith("/web/") ? `.${base.slice(4)}` : `..${base}`;
  return ["", ".ts", ".tsx", "/index.ts", "/index.tsx"]
    .map((end) => relative + end)
    .find((path) => path in files);
}

describe("the page", () => {
  it("reaches neither Tauri nor the state of the app, even through a shared file", () => {
    const seen = new Map<string, string>([["./main.tsx", ""]]);
    for (const [path] of seen) {
      for (const [, name] of files[path].matchAll(
        /(?:from|import)\s*\(?\s*["']([^"']+)["']/g,
      )) {
        expect(name, `imported by ${path}`).not.toMatch(
          /^@tauri-apps|^@\/(stores|lib\/(api|tauri))|\/stores\//,
        );
        const next = resolve(path, name);
        if (next) seen.set(next, path);
      }
    }
    // The shared files are followed too.
    expect([...seen.keys()]).toEqual(
      expect.arrayContaining([
        "./LineRow.tsx",
        "../components/ui/button.tsx",
        "../lib/highlight-utils.tsx",
      ]),
    );
  });

  it("writes no HTML of its own", () => {
    const own = Object.entries(files).filter(([path]) => path.startsWith("./"));
    expect(own.length).toBeGreaterThan(10);
    for (const [path, text] of own) {
      expect(text, path).not.toMatch(/dangerouslySetInnerHTML|innerHTML/);
    }
  });

  it("says the same things in both languages", () => {
    const keys = (value: object, above = ""): string[] =>
      Object.entries(value).flatMap(([key, value]) =>
        typeof value === "string"
          ? [`${above}${key} ${value.match(/\{\{\w+\}\}/g)?.sort() ?? ""}`]
          : keys(value, `${above}${key}.`),
      );
    expect(keys(fr)).toEqual(keys(en));
  });
});
