import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Api } from "./api";
import { useExplain, useNumber } from "./format";
import { LineList, type Start } from "./LineList";
import { PAGE } from "./rows";
import type { Filter, Status } from "./types";
import type { CheckState } from "./useCheck";
import type { Corrections } from "./useCorrections";
import type { Drafts } from "./useDrafts";

const FILTERS: Filter[] = ["all", "toCorrect", "pointedOut", "untranslated"];

const isChecked = (filter: Filter) =>
  filter === "toCorrect" || filter === "pointedOut";

interface LinesScreenProps {
  api: Api;
  status: Status;
  /** The first one shown. */
  filter: Filter;
  drafts: Drafts;
  corrections: Corrections;
  check: CheckState;
}

interface Asked {
  filter: Filter;
  search: string;
  offset: number;
  start: Start;
  /** Goes up to read the same list again. */
  round: number;
}

export function LinesScreen(props: LinesScreenProps) {
  const { api, status, drafts, corrections, check } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const [asked, setAsked] = useState<Asked>(() => {
    // Back to the last line read, in the list where it has a place.
    const position = props.filter === "all" ? status.position : null;
    return {
      filter: props.filter,
      search: "",
      offset: position ? Math.floor(position.offset / PAGE) * PAGE : 0,
      start: position ? position.segmentId : "first",
      round: 0,
    };
  });
  const [typed, setTyped] = useState("");
  const { filter, search } = asked;

  const { ask } = check;
  useEffect(() => {
    if (isChecked(filter)) ask();
  }, [ask, filter]);

  // A translation that ends has changed what the last check has seen.
  const hasResult = check.result !== undefined;
  const wasBusy = useRef(status.busy);
  useEffect(() => {
    if (wasBusy.current && !status.busy && hasResult) ask();
    wasBusy.current = status.busy;
  }, [ask, hasResult, status.busy]);

  const show = (filter: Filter) => {
    // The control has no search.
    const search = isChecked(filter) ? "" : typed;
    if (isChecked(filter)) setTyped("");
    // The same one again: read it again.
    if (filter === asked.filter && isChecked(filter)) ask();
    const round = asked.round + 1;
    setAsked({ filter, search, offset: 0, start: null, round });
  };
  // Once the typing pauses.
  useEffect(() => {
    if (typed === search) return;
    const timer = setTimeout(() => {
      setAsked((asked) => ({
        filter: isChecked(asked.filter) ? "all" : asked.filter,
        search: typed,
        offset: 0,
        start: null,
        round: asked.round + 1,
      }));
    }, 300);
    return () => clearTimeout(timer);
  }, [typed, search]);

  const counts: Record<Filter, number | undefined> = {
    all: status.stats.totalSegments,
    toCorrect: check.result?.toCorrect,
    pointedOut: check.result?.pointedOut,
    untranslated: status.stats.untranslatedCount,
  };

  return (
    <main className="flex min-h-0 flex-1 flex-col">
      <h1 className="sr-only">{t("screens.lines")}</h1>
      <div className="flex flex-wrap items-center gap-2 border-b px-4 py-2">
        <div
          role="group"
          aria-label={t("filters.label")}
          className="flex flex-wrap gap-1"
        >
          {FILTERS.map((name) => {
            const count = counts[name];
            return (
              <Button
                key={name}
                variant={name === filter ? "default" : "outline"}
                aria-pressed={name === filter}
                onClick={() => show(name)}
              >
                {t(`filters.${name}`)}
                {count !== undefined && ` (${number(count)})`}
              </Button>
            );
          })}
        </div>
        <Input
          type="search"
          className="min-w-48 flex-1 sm:max-w-sm"
          aria-label={t("search")}
          placeholder={t("search")}
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
      </div>
      <LineList
        key={`${filter} ${search} ${asked.offset} ${asked.round}`}
        api={api}
        status={status}
        filter={filter}
        search={search}
        offset={asked.offset}
        start={asked.start}
        drafts={drafts}
        corrections={corrections}
        check={check}
        turn={(offset, start) => setAsked({ ...asked, offset, start })}
      />
      <Bar {...props} />
    </main>
  );
}

/** What was just done, and what is left: always there, whatever is scrolled. */
function Bar({ status, drafts, corrections, check }: LinesScreenProps) {
  const { t } = useTranslation();
  const explain = useExplain();
  const number = useNumber();
  const last =
    corrections.last?.projectId === status.id ? corrections.last : null;
  const left = check.result?.toCorrect;
  // Only the whole check says so (WB-D10), and only about what it has seen.
  const nothingLeft =
    check.upToDate &&
    !status.busy &&
    left === 0 &&
    status.stats.untranslatedCount === 0;
  return (
    <div className="flex min-h-12 flex-wrap items-center gap-x-6 gap-y-1 border-t bg-card px-4 py-1 text-sm">
      <div className="flex min-w-0 flex-1 items-center gap-2" role="status">
        {last ? (
          <>
            <span className="min-w-0 truncate">
              {last.refused ??
                (last.undone
                  ? t("undone")
                  : last.line.target
                    ? t("saved", { text: last.line.target })
                    : t("savedEmpty"))}
            </span>
            {!last.undone && !last.refused && (
              <Button variant="outline" size="sm" onClick={corrections.undo}>
                {t("undo")}
              </Button>
            )}
          </>
        ) : (
          <span className="text-muted-foreground">{t("keys")}</span>
        )}
      </div>
      {drafts.count > 0 && (
        <span>{t("unsavedCount", { count: drafts.count })}</span>
      )}
      <div role="status" className="font-medium">
        {check.running
          ? t("checking")
          : check.error
            ? t("checkFailed", { message: explain(check.error) })
            : nothingLeft
              ? `${t("nothingLeft")}${status.waiting?.projectId === status.id ? ` ${t("backToTerminal")}` : ""}`
              : !!left &&
                t("leftToCorrect", { count: left, number: number(left) })}
      </div>
    </div>
  );
}
