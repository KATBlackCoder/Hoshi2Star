import { useCallback, useEffect, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Api } from "./api";
import { useExplain, useNumber } from "./format";
import { LineList, type Start } from "./LineList";
import { Pager } from "./Pager";
import { pageStart, seenLine } from "./rows";
import type { Filter, Lines, Status } from "./types";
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
  /** Lines per page. */
  size: number;
  resize: (size: number) => void;
}

interface Asked {
  filter: Filter;
  search: string;
  /** Identifier of the only file shown; empty for all of them. */
  file: string;
  offset: number;
  start: Start;
  /** Goes up to read the same list again. */
  round: number;
}

export function LinesScreen(props: LinesScreenProps) {
  const { api, status, drafts, corrections, check, size, resize } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const [asked, setAsked] = useState<Asked>(() => {
    // Back to the last line read, in the list where it has a place.
    const position = props.filter === "all" ? status.position : null;
    return {
      filter: props.filter,
      search: "",
      file: "",
      offset: position ? pageStart(position.offset, size) : 0,
      start: { line: position?.segmentId, isFocused: true },
      round: 0,
    };
  });
  const [typed, setTyped] = useState("");
  const { filter, search, file, offset, round } = asked;
  const checked = isChecked(filter);
  const known = check.result?.number;

  const { ask } = check;
  useEffect(() => {
    if (checked) ask();
  }, [ask, checked, filter]);

  // A translation that ends has changed what the last check has seen.
  const hasResult = check.result !== undefined;
  const wasBusy = useRef(status.busy);
  useEffect(() => {
    if (wasBusy.current && !status.busy && hasResult) ask();
    wasBusy.current = status.busy;
  }, [ask, hasResult, status.busy]);

  // The list keeps its lines until the user, or a check, asks for others.
  const list = useQuery<Lines>({
    queryKey: [
      "lines",
      status.id,
      { filter, search, file, offset, size, round },
      checked && known,
    ],
    queryFn: ({ signal }) => {
      const part = { search, file, offset, limit: size };
      return checked
        ? api.check(status.id, { ...part, filter, known }, signal)
        : api.lines(
            status.id,
            { ...part, untranslated: filter === "untranslated" || undefined },
            signal,
          );
    },
    enabled: !checked || known !== undefined,
    staleTime: Infinity,
    gcTime: 0,
    // The number of pages stays in place while another one is read.
    placeholderData: (last) => last,
  });
  const files = useQuery({
    queryKey: ["files", status.id, status.stats.totalSegments],
    queryFn: ({ signal }) => api.files(status.id, signal),
    staleTime: Infinity,
  });

  /** Another list, from its first line. */
  const show = (part: Partial<Pick<Asked, "filter" | "search" | "file">>) =>
    setAsked((asked) => ({
      ...asked,
      ...part,
      offset: 0,
      start: null,
      round: asked.round + 1,
    }));
  // Once the typing pauses.
  useEffect(() => {
    if (typed === search) return;
    const timer = setTimeout(() => show({ search: typed }), 300);
    return () => clearTimeout(timer);
  }, [typed, search]);

  const turn = useCallback((offset: number, start: Start) => {
    setAsked((asked) => ({ ...asked, offset, start }));
  }, []);
  const box = useRef<HTMLDivElement>(null);

  const total = list.data?.total ?? 0;
  const pages = Math.max(1, Math.ceil(total / size));
  const counts: Record<Filter, number | undefined> = {
    all: status.stats.totalSegments,
    toCorrect: check.result?.toCorrect,
    pointedOut: check.result?.pointedOut,
    untranslated: status.stats.untranslatedCount,
  };
  const whole = counts[filter];
  const isNarrowed = search !== "" || file !== "";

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
                onClick={() => {
                  // The same one again: read it again.
                  if (name === filter && checked) ask();
                  show({ filter: name, search: typed });
                }}
              >
                {t(`filters.${name}`)}
                {count !== undefined && ` (${number(count)})`}
              </Button>
            );
          })}
        </div>
        <select
          aria-label={t("files.label")}
          className="h-10 max-w-full min-w-0 truncate rounded-lg border border-input bg-background px-2 text-sm max-sm:flex-1 sm:max-w-64"
          value={file}
          onChange={(event) =>
            show({ file: event.target.value, search: typed })
          }
        >
          <option value="">
            {t("files.all", { number: number(status.stats.totalSegments) })}
          </option>
          {files.data?.files.map(({ id, name, lines }) => (
            <option key={id} value={id}>
              {t("files.one", { name, number: number(lines) })}
            </option>
          ))}
        </select>
        <Input
          type="search"
          className="min-w-40 flex-1 sm:max-w-sm"
          aria-label={t("search")}
          placeholder={t("search")}
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
      </div>
      <LineList
        key={`${filter} ${search} ${file} ${offset} ${size} ${round}`}
        api={api}
        status={status}
        found={list.isPlaceholderData ? undefined : list.data}
        total={total}
        // The check of the first opening, or a list being read.
        waiting={
          checked && !known && !check.error
            ? "checking"
            : list.isFetching
              ? "loading"
              : null
        }
        error={list.error ?? (checked && !known ? check.error : null)}
        retry={() => (checked && !known ? ask() : void list.refetch())}
        empty={t(isNarrowed ? "empty.narrowed" : `empty.${filter}`)}
        // Only the order of the game tells where the user is in it.
        isInOrder={filter === "all" && search === ""}
        offset={offset}
        size={size}
        start={asked.start}
        drafts={drafts}
        corrections={corrections}
        known={known}
        turn={turn}
        box={box}
      />
      {(total > 0 || isNarrowed) && (
        <div className="flex flex-wrap items-center gap-x-6 gap-y-2 border-t px-4 py-2 text-sm">
          <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
            {total > 0 && (
              <span className="tabular-nums">
                {t("range", {
                  first: number(Math.min(offset + 1, total)),
                  last: number(Math.min(offset + size, total)),
                  total: number(total),
                })}
              </span>
            )}
            {isNarrowed && whole !== undefined && (
              <>
                <span className="text-muted-foreground">
                  {t("narrowed", {
                    total: number(total),
                    all: number(whole),
                  })}
                </span>
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => {
                    setTyped("");
                    show({ file: "", search: "" });
                  }}
                >
                  {t("showAll")}
                </Button>
              </>
            )}
          </div>
          <Pager
            page={Math.min(offset / size + 1, pages)}
            pages={pages}
            size={size}
            go={(page) =>
              turn((page - 1) * size, { line: undefined, isFocused: true })
            }
            resize={(size) => {
              // The same line stays in sight.
              const line = seenLine(box.current) ?? undefined;
              const index = list.data?.lines.findIndex(({ id }) => id === line);
              turn(pageStart(offset + Math.max(index ?? 0, 0), size), {
                line,
                isFocused: false,
              });
              resize(size);
            }}
          />
        </div>
      )}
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
    <div className="flex flex-wrap items-center gap-x-6 sm:min-h-12 gap-y-1 border-t bg-card px-4 py-1 text-sm">
      <div
        className="flex min-w-0 flex-1 items-center gap-2 max-sm:basis-full"
        role="status"
      >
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
          <span className="text-muted-foreground max-sm:hidden">
            {t("keys")}
          </span>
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
