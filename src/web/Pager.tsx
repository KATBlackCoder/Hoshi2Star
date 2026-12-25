import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useNumber } from "./format";
import { SIZES } from "./rows";

/** Which page is shown, another one to go to, and how much each one holds. */
export function Pager({
  page,
  pages,
  size,
  previous,
  next,
  go,
  resize,
}: {
  /** From 1. */
  page: number;
  pages: number;
  size: number;
  /** Nothing when there is none. */
  previous: (() => void) | undefined;
  next: (() => void) | undefined;
  go: (page: number) => void;
  resize: (size: number) => void;
}) {
  const { t } = useTranslation();
  const number = useNumber();
  const id = useId();
  const [typed, setTyped] = useState<string | null>(null);
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2 max-sm:contents">
      <label className="flex items-center gap-2">
        {t("pages.size")}
        <select
          className="h-10 rounded-lg border border-input bg-background px-2"
          value={size}
          onChange={(event) => resize(Number(event.target.value))}
        >
          {SIZES.map((size) => (
            <option key={size}>{size}</option>
          ))}
        </select>
      </label>
      <nav aria-label={t("pages.label")} className="flex items-center gap-2">
        <Button variant="outline" disabled={!previous} onClick={previous}>
          {t("previous")}
        </Button>
        <form
          className="flex items-center gap-2 whitespace-nowrap"
          onSubmit={(event) => {
            event.preventDefault();
            const asked = Number(typed || page);
            setTyped(null);
            go(Math.max(asked, 1));
          }}
        >
          <label htmlFor={id}>{t("pages.page")}</label>
          <Input
            id={id}
            className="w-16 text-center tabular-nums"
            inputMode="numeric"
            enterKeyHint="go"
            autoComplete="off"
            title={t("pages.type")}
            value={typed ?? page}
            onFocus={(event) => event.target.select()}
            onChange={(event) =>
              setTyped(event.target.value.replace(/\D/g, "").slice(0, 9))
            }
            onBlur={() => setTyped(null)}
          />
          <span className="tabular-nums">
            {t("pages.of", { pages: number(pages) })}
          </span>
        </form>
        <Button variant="outline" disabled={!next} onClick={next}>
          {t("next")}
        </Button>
      </nav>
    </div>
  );
}
