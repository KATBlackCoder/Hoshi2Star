import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Api } from "./api";
import { ExportButton, ExportPanel } from "./ExportPanel";
import { useExplain, useNumber } from "./format";
import { LineList, type Start } from "./LineList";
import { Pager } from "./Pager";
import { pageStart, placeOf, seenLine, type Place } from "./rows";
import type { Filter, Lines, Session, Status, Target } from "./types";
import type { CheckState } from "./useCheck";
import type { Corrections, Written } from "./useCorrections";
import type { Drafts } from "./useDrafts";
import type { ExportState } from "./useExport";

const FILTERS: Filter[] = ["all", "toCorrect", "pointedOut", "untranslated"];

const isChecked = (filter: Filter) =>
  filter === "toCorrect" || filter === "pointedOut";

const FIRST: Start = { line: undefined, isFocused: true };

interface LinesScreenProps {
  api: Api;
  status: Status;
  /** The first one shown. */
  filter: Filter;
  /** At first, only the lines translated without this name. */
  without: Target["without"];
  drafts: Drafts;
  corrections: Corrections;
  check: CheckState;
  exporting: ExportState;
  names: Session["names"];
  /** Lines per page. */
  size: number;
  resize: (size: number) => void;
}

interface Asked {
  filter: Filter;
  search: string;
  /** Identifier of the only file shown; empty for all of them. */
  file: string;
  without: Target["without"];
  place: Place;
  start: Start;
  /** Goes up with each page: its lines are then new ones. */
  round: number;
  /** What the lines of the same page were last read after: a check, and a
   * correction undone. */
  known: number | undefined;
  undone: Written | null;
}

export function LinesScreen(props: LinesScreenProps) {
  const { api, status, drafts, corrections, check, size, resize } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const [asked, setAsked] = useState<Asked>(() => {
    // Back to the last line read, in the list where it has a place.
    const position =
      props.filter === "all" && !props.without ? status.position : null;
    return {
      filter: props.filter,
      search: "",
      file: "",
      without: props.without,
      place: { offset: position ? pageStart(position.offset, size) : 0 },
      start: { line: position?.segmentId, isFocused: true },
      round: 0,
      known: undefined,
      undone: null,
    };
  });
  const [typed, setTyped] = useState("");
  const { filter, search, file, without, place, round, known } = asked;
  const checked = isChecked(filter);

  const { ask, running, error: checkError } = check;
  useEffect(() => {
    if (checked) ask();
  }, [ask, checked, filter]);

  // The state of a line comes from the check of the whole game: made once for
  // the other lists, when nothing else works on the game. The status is late to
  // tell that an export has begun here.
  const hasResult = check.result !== undefined;
  const isUnknown = !checked && !hasResult && !running && !checkError;
  const isWorking = status.busy || props.exporting.isRunning;
  useEffect(() => {
    if (isUnknown && !isWorking) ask();
  }, [ask, isUnknown, isWorking]);

  // A translation that ends has changed what the last check has seen.
  const isTranslating = status.busy && !props.exporting.isRunning;
  const wasTranslating = useRef(isTranslating);
  useEffect(() => {
    if (wasTranslating.current && !status.busy && hasResult) ask();
    wasTranslating.current = isTranslating;
  }, [ask, hasResult, isTranslating, status.busy]);

  // Outside the lists of the check, only one that has seen every correction
  // tells about a line: the marks already there stay meanwhile.
  const judging =
    check.upToDate && !isTranslating ? check.result?.number : undefined;

  // The list keeps its lines until the user, or a check, asks for others.
  const list = useQuery<Lines>({
    queryKey: [
      "lines",
      status.id,
      {
        filter,
        search,
        file,
        without: without?.id,
        place,
        size,
        round,
        known,
        undone: asked.undone,
      },
    ],
    queryFn: ({ signal }) => {
      const part = { search, file, ...place, limit: size };
      return checked
        ? api.check(status.id, { ...part, filter, known }, signal)
        : api.lines(
            status.id,
            {
              ...part,
              term: without?.id,
              untranslated: filter === "untranslated" || undefined,
            },
            signal,
          );
    },
    enabled: !checked || known !== undefined,
    staleTime: Infinity,
    gcTime: 0,
    // The number of pages stays in place while another one is read.
    placeholderData: (last) => last,
  });
  const found = list.isPlaceholderData ? undefined : list.data;

  // A check, or a line back in the list, moves the lines: the page still starts
  // where it did. A correction undone on this page changes nothing here.
  const lastKnown = checked ? check.result?.number : undefined;
  const { last } = corrections;
  const undone =
    last?.undone &&
    last !== asked.undone &&
    found &&
    !checked &&
    !found.lines.some(({ id }) => id === last.line.id)
      ? last
      : asked.undone;
  if (lastKnown !== known || undone !== asked.undone) {
    const first = found?.lines[0];
    setAsked({
      ...asked,
      known: lastKnown,
      undone,
      place: first ? placeOf("from", first) : place,
    });
  }
  const files = useQuery({
    queryKey: ["files", status.id, status.stats.totalSegments],
    queryFn: ({ signal }) => api.files(status.id, signal),
    staleTime: Infinity,
  });

  /** Another list, from its first line. */
  const show = (
    part: Partial<Pick<Asked, "filter" | "search" | "file" | "without">>,
  ) =>
    setAsked((asked) => ({
      ...asked,
      ...part,
      place: { offset: 0 },
      start: null,
      round: asked.round + 1,
    }));
  // Once the typing pauses.
  useEffect(() => {
    if (typed === search) return;
    const timer = setTimeout(() => show({ search: typed }), 300);
    return () => clearTimeout(timer);
  }, [typed, search]);

  const turn = useCallback((place: Place, start: Start = FIRST) => {
    setAsked((asked) => ({
      ...asked,
      place,
      start,
      round: asked.round + 1,
    }));
  }, []);
  const box = useRef<HTMLDivElement>(null);

  const total = list.data?.total ?? 0;
  const offset = list.data?.offset ?? 0;
  const lines = list.data?.lines ?? [];
  const end = offset + lines.length;
  // A page may start anywhere: the ones before and after are counted apart.
  const page = Math.ceil(offset / size) + 1;
  const pages = page + Math.ceil(Math.max(0, total - end) / size);
  const [first, final] = [lines[0], lines[lines.length - 1]];
  const previous =
    first && offset > 0 ? () => turn(placeOf("before", first)) : undefined;
  const next = useMemo(
    () =>
      final && end < total ? () => turn(placeOf("after", final)) : undefined,
    [final, end, total, turn],
  );
  const goToLast = useCallback(
    () => turn({ offset: pageStart(total - 1, size) }, null),
    [total, size, turn],
  );
  const counts: Record<Filter, number | undefined> = {
    all: status.stats.totalSegments,
    toCorrect: check.result?.toCorrect,
    pointedOut: check.result?.pointedOut,
    untranslated: status.stats.untranslatedCount,
  };
  const whole = counts[filter];
  // The lines without a name are none of these lists.
  const shown = without ? null : filter;
  const isNarrowed = search !== "" || file !== "" || !!without;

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
                variant={name === shown ? "default" : "outline"}
                aria-pressed={name === shown}
                onClick={() => {
                  // The same one again: read it again.
                  if (name === filter && checked) ask();
                  show({ filter: name, search: typed, without: undefined });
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
      {without && (
        <p role="status" className="text-safe border-b px-4 py-2 text-sm">
          {t("withoutName", {
            source: without.source,
            target: without.target,
          })}
        </p>
      )}
      <LineList
        key={round}
        api={api}
        status={status}
        found={found}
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
        empty={t(
          without && !search && !file
            ? "empty.withoutName"
            : isNarrowed
              ? "empty.narrowed"
              : `empty.${filter}`,
        )}
        // Only the order of the game tells where the user is in it.
        isInOrder={shown === "all" && search === ""}
        start={asked.start}
        drafts={drafts}
        corrections={corrections}
        known={checked ? known : judging}
        next={next}
        goToLast={goToLast}
        box={box}
      />
      {(total > 0 || isNarrowed) && (
        <div className="flex flex-wrap items-center gap-x-6 gap-y-2 border-t px-4 py-2 text-sm">
          <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
            {total > 0 && (
              <span className="tabular-nums">
                {t("range", {
                  first: number(Math.min(offset + 1, total)),
                  last: number(end),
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
                    show({ file: "", search: "", without: undefined });
                  }}
                >
                  {t("showAll")}
                </Button>
              </>
            )}
          </div>
          <Pager
            page={page}
            pages={pages}
            size={size}
            previous={previous}
            next={next}
            go={(page) =>
              // Too far leads to the last one.
              turn({
                offset: Math.min((page - 1) * size, pageStart(total - 1, size)),
              })
            }
            resize={(size) => {
              // The same line stays in sight.
              const id = seenLine(box.current);
              const line = lines.find((line) => line.id === id) ?? first;
              turn(line ? placeOf("around", line) : { offset: 0 }, {
                line: id ?? undefined,
                isFocused: false,
              });
              resize(size);
            }}
          />
        </div>
      )}
      <ExportPanel
        api={api}
        status={status}
        exporting={props.exporting}
        names={props.names}
        toCorrect={() => {
          ask();
          setTyped("");
          show({
            filter: "toCorrect",
            search: "",
            file: "",
            without: undefined,
          });
        }}
      />
      <Bar {...props} />
    </main>
  );
}

/** What was just done, and what is left: always there, whatever is scrolled. */
function Bar(props: LinesScreenProps) {
  const { status, drafts, corrections, check, exporting, names } = props;
  const { t } = useTranslation();
  const explain = useExplain();
  const number = useNumber();
  const last =
    corrections.last?.projectId === status.id ? corrections.last : null;
  const left = check.result?.toCorrect;
  const isWaiting =
    status.waiting?.projectId === status.id &&
    status.waiting.screen !== "names";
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
              ? `${t("nothingLeft")}${isWaiting ? ` ${t("backToTerminal")}` : ""}`
              : !!left &&
                t("leftToCorrect", { count: left, number: number(left) })}
      </div>
      {nothingLeft && (
        <ExportButton status={status} exporting={exporting} names={names} />
      )}
    </div>
  );
}
