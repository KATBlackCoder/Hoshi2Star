import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import type { Api } from "./api";
import { REFRESH } from "./refresh";
import { merged, PAGE } from "./rows";
import { useExplain, useNumber } from "./format";
import { LineRow } from "./LineRow";
import type { Filter, Line, Lines, Status } from "./types";
import type { CheckState } from "./useCheck";
import type { Corrections } from "./useCorrections";
import type { Drafts } from "./useDrafts";

/** A line is read once the user has stayed on it. */
const READ = 800;

/** The line to start from; null to leave the keyboard where it is. */
export type Start = "first" | (string & {}) | null;

interface LineListProps {
  api: Api;
  status: Status;
  filter: Filter;
  search: string;
  offset: number;
  start: Start;
  drafts: Drafts;
  corrections: Corrections;
  check: CheckState;
  turn: (offset: number, start: Start) => void;
}

export function LineList(props: LineListProps) {
  const { api, status, filter, search, offset, start, turn } = props;
  const { drafts, corrections, check } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const explain = useExplain();
  const projectId = status.id;
  const checked = filter === "toCorrect" || filter === "pointedOut";
  const known = check.result?.number;

  // The list keeps its lines until the user, or a check, asks for others.
  const list = useQuery<Lines>({
    queryKey: ["lines", projectId, filter, search, offset, checked && known],
    queryFn: ({ signal }) =>
      checked
        ? api.check(projectId, { filter, known, offset, limit: PAGE }, signal)
        : api.lines(
            projectId,
            {
              search,
              untranslated: filter === "untranslated" || undefined,
              offset,
              limit: PAGE,
            },
            signal,
          ),
    enabled: !checked || known !== undefined,
    staleTime: Infinity,
    gcTime: 0,
    placeholderData: (last) => last,
  });

  const [active, setActive] = useState<string | null>(null);
  const [rows, setRows] = useState<{ from?: Line[]; lines: Line[] }>({
    lines: [],
  });

  // Their texts follow what is written elsewhere (WB-D5).
  const ids = useMemo(
    () => rows.lines.map(({ id }) => id).join(","),
    [rows.lines],
  );
  const texts = useQuery<Lines>({
    queryKey: ["texts", projectId, ids],
    queryFn: ({ signal }) => api.lines(projectId, { ids }, signal),
    enabled: ids !== "",
    initialData: { total: 0, offset: 0, lines: rows.lines },
    staleTime: REFRESH,
    gcTime: 0,
    refetchInterval: REFRESH,
  });
  const verdicts = useQuery({
    queryKey: ["verdicts", projectId, known, ids],
    queryFn: ({ signal }) => api.check(projectId, { known, ids }, signal),
    enabled: ids !== "" && known !== undefined,
    staleTime: Infinity,
    gcTime: 0,
    placeholderData: (last) => last,
  });
  const lines = rows.lines.map((row) => {
    const line = texts.data.lines.find(({ id }) => id === row.id) ?? row;
    // A verdict is about one text: none is better than the one of another.
    const verdict = [
      verdicts.data?.lines.find(({ id }) => id === row.id),
      corrections.judged.get(row.id),
      row,
    ].find((judged) => judged?.verdict && judged.target === line.target);
    return { ...line, verdict: verdict?.verdict };
  });
  const found = list.data?.lines;
  if (found && found !== rows.from) {
    const isEdited = (id: string) => id === active || !!drafts.get(id);
    setRows({ from: found, lines: merged(lines, found, isEdited) });
  }

  const box = useRef<HTMLDivElement>(null);
  const fields = useRef(new Map<string, HTMLTextAreaElement>());
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const reading = useCallback(
    (id: string) => {
      clearTimeout(timer.current);
      timer.current = setTimeout(() => {
        // Lost if it fails: the page already says that nobody answers.
        api.read(projectId, id).catch(() => undefined);
      }, READ);
    },
    [api, projectId],
  );
  const onScroll = () => {
    // Only the whole list tells where the user is in the game.
    if (filter !== "all" || search || !box.current) return;
    const { top, bottom } = box.current.getBoundingClientRect();
    const isSeen = (id: string) => {
      const field = fields.current.get(id)?.getBoundingClientRect();
      return !!field && field.top < bottom && field.bottom > top;
    };
    if (active && isSeen(active)) return;
    const first = rows.lines.find(({ id }) => isSeen(id));
    if (first) reading(first.id);
  };

  const started = useRef(false);
  const isLoaded = rows.lines.length > 0;
  useEffect(() => {
    if (!isLoaded || started.current) return;
    started.current = true;
    if (!start) return;
    const [first] = fields.current.values();
    const field = start === "first" ? first : fields.current.get(start);
    (field ?? first)?.focus({ preventScroll: true });
    (field ?? first)?.scrollIntoView({ block: "center" });
  }, [isLoaded, start]);

  const total = list.data?.total ?? 0;
  const hasNext = offset + PAGE < total;
  const leave = (index: number, saved: Promise<boolean>) => {
    const next = rows.lines[index + 1];
    if (next) fields.current.get(next.id)?.focus();
    // A refusal has to be seen: the line is left only once it is saved.
    else if (hasNext) {
      void saved.then((isSaved) => isSaved && turn(offset + PAGE, "first"));
    }
  };
  // The check of the first opening, or a list being read.
  const isWaiting = checked && !known ? !check.error : list.isPending;
  const error = list.error ?? (checked && !known ? check.error : null);

  return (
    <div
      ref={box}
      onScroll={onScroll}
      className="min-h-0 flex-1 overflow-y-auto"
      aria-busy={isWaiting || list.isPlaceholderData}
    >
      {error && rows.lines.length === 0 ? (
        <div role="alert" className="flex items-center gap-3 p-6">
          <p>{t("failed", { message: explain(error) })}</p>
          <Button
            variant="outline"
            onClick={() =>
              checked && !known ? check.ask() : void list.refetch()
            }
          >
            {t("retry")}
          </Button>
        </div>
      ) : isWaiting ? (
        <p className="p-6 text-muted-foreground">
          {t(checked ? "checking" : "loading")}
        </p>
      ) : (
        rows.lines.length === 0 && (
          <p className="p-6 text-muted-foreground">
            {t(search ? "empty.search" : `empty.${filter}`)}
          </p>
        )
      )}
      <ol className="divide-y">
        {lines.map((line, index) => (
          <LineRow
            key={line.id}
            api={api}
            status={status}
            line={line}
            draft={drafts.get(line.id)}
            isSaving={corrections.saving.has(line.id)}
            error={corrections.errors.get(line.id)}
            field={(field) => {
              if (field) fields.current.set(line.id, field);
              else fields.current.delete(line.id);
            }}
            onFocus={() => {
              setActive(line.id);
              reading(line.id);
            }}
            onType={(text) => drafts.type(line, text)}
            onDrop={() => drafts.drop(line.id)}
            onSave={(text, expected) =>
              corrections.save(projectId, line.id, text, expected)
            }
            onNext={(saved) => leave(index, saved)}
          />
        ))}
      </ol>
      {total > 0 && (offset > 0 || hasNext) && (
        <nav className="flex items-center justify-center gap-3 border-t p-3">
          <Button
            variant="outline"
            disabled={offset === 0}
            onClick={() => turn(Math.max(0, offset - PAGE), "first")}
          >
            {t("previous")}
          </Button>
          <span className="text-sm tabular-nums">
            {t("range", {
              first: number(offset + 1),
              last: number(Math.min(offset + PAGE, total)),
              total: number(total),
            })}
          </span>
          <Button
            variant="outline"
            disabled={!hasNext}
            onClick={() => turn(offset + PAGE, "first")}
          >
            {t("next")}
          </Button>
        </nav>
      )}
    </div>
  );
}
