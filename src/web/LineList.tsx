import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type RefObject,
} from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import type { Api } from "./api";
import { useExplain } from "./format";
import { LineRow } from "./LineRow";
import { PageTable } from "./PageTable";
import { REFRESH } from "./refresh";
import { merged, pageStart, seenLine } from "./rows";
import type { Line, Lines, Status } from "./types";
import type { Corrections } from "./useCorrections";
import type { Drafts } from "./useDrafts";

/** A line is read once the user has stayed on it. */
const READ = 800;

/** The line to start from, or the first one; null to stay at the top. */
export type Start = { line: string | undefined; isFocused: boolean } | null;

interface LineListProps {
  api: Api;
  status: Status;
  /** The lines of this page, once read. */
  found: Lines | undefined;
  /** Lines of the whole list, the last known while it is read again. */
  total: number;
  waiting: "checking" | "loading" | null;
  error: Error | null;
  retry: () => void;
  /** What to say without any line. */
  empty: string;
  isInOrder: boolean;
  offset: number;
  size: number;
  start: Start;
  drafts: Drafts;
  corrections: Corrections;
  /** Number of the last check. */
  known: number | undefined;
  turn: (offset: number, start: Start) => void;
  box: RefObject<HTMLDivElement | null>;
}

/** One page of lines. */
export function LineList(props: LineListProps) {
  const { api, status, found, total, waiting, error, retry } = props;
  const { empty, start, isInOrder, offset, size, known, turn, box } = props;
  const { drafts, corrections } = props;
  const { t } = useTranslation();
  const explain = useExplain();
  const projectId = status.id;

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
  // The same objects as long as nothing changes: only the row being typed in
  // is drawn again.
  const { judged } = corrections;
  const lines = useMemo(() => {
    const byId = (lines: Line[] = []) =>
      new Map(lines.map((line) => [line.id, line]));
    const [now, checked] = [byId(texts.data.lines), byId(verdicts.data?.lines)];
    return rows.lines.map((row) => {
      const line = now.get(row.id) ?? row;
      // A verdict is about one text: none is better than the one of another.
      const verdict = [checked.get(row.id), judged.get(row.id), row].find(
        (judged) => judged?.verdict && judged.target === line.target,
      );
      return { ...line, verdict: verdict?.verdict };
    });
  }, [rows.lines, texts.data, verdicts.data, judged]);
  if (found && found.lines !== rows.from) {
    const isEdited = (id: string) => id === active || !!drafts.get(id);
    setRows({
      from: found.lines,
      lines: merged(lines, found.lines, isEdited),
    });
  }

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
    const line = isInOrder && seenLine(box.current);
    if (line && line !== active) reading(line);
  };

  const started = useRef(false);
  const isLoaded = rows.lines.length > 0;
  useEffect(() => {
    if (!isLoaded || started.current) return;
    started.current = true;
    if (!start) return;
    const [first] = fields.current.values();
    const field = (start.line && fields.current.get(start.line)) || first;
    if (start.isFocused) field?.focus({ preventScroll: true });
    const block = start.isFocused ? "center" : "start";
    field?.closest("tr")?.scrollIntoView({ block });
  }, [isLoaded, start]);

  // The lines of the last page were all corrected: there is one less.
  const isPast = found !== undefined && !isLoaded && total > 0;
  useEffect(() => {
    if (isPast) turn(pageStart(total - 1, size), null);
  }, [isPast, size, total, turn]);

  const field = useCallback((id: string, field: HTMLTextAreaElement | null) => {
    if (field) fields.current.set(id, field);
    else fields.current.delete(id);
  }, []);
  const onFocus = useCallback(
    (id: string) => {
      setActive(id);
      reading(id);
    },
    [reading],
  );
  const { save } = corrections;
  const onSave = useCallback(
    (id: string, text: string, expected: string) =>
      save(projectId, id, text, expected),
    [save, projectId],
  );
  const hasNext = offset + size < total;
  const onNext = useCallback(
    (id: string, saved: Promise<boolean>) => {
      const index = rows.lines.findIndex((line) => line.id === id);
      const next = rows.lines[index + 1];
      if (next) fields.current.get(next.id)?.focus();
      // A refusal has to be seen: the line is left only once it is saved.
      else if (hasNext) {
        void saved.then(
          (isSaved) =>
            isSaved &&
            turn(offset + size, { line: undefined, isFocused: true }),
        );
      }
    },
    [rows.lines, hasNext, offset, size, turn],
  );

  return (
    <PageTable
      label={t("screens.lines")}
      columns={[
        { name: t("columns.number"), width: "w-18" },
        { name: t("columns.file"), width: "w-36" },
        { name: t("columns.source") },
        { name: t("columns.target") },
        { name: t("columns.state"), width: "w-32" },
      ]}
      isBusy={waiting !== null}
      box={box}
      onScroll={onScroll}
      message={
        isLoaded ? null : error ? (
          <div role="alert" className="flex items-center gap-3 p-6">
            <p>{t("failed", { message: explain(error) })}</p>
            <Button variant="outline" onClick={retry}>
              {t("retry")}
            </Button>
          </div>
        ) : (
          <p className="p-6 text-muted-foreground">
            {waiting || isPast ? t(waiting ?? "loading") : empty}
          </p>
        )
      }
    >
      {lines.map((line) => (
        <LineRow
          key={line.id}
          api={api}
          status={status}
          line={line}
          draft={drafts.get(line.id)}
          isActive={line.id === active}
          isSaving={corrections.saving.has(line.id)}
          error={corrections.errors.get(line.id)}
          field={field}
          onFocus={onFocus}
          onType={drafts.type}
          onDrop={drafts.drop}
          onSave={onSave}
          onNext={onNext}
        />
      ))}
    </PageTable>
  );
}
