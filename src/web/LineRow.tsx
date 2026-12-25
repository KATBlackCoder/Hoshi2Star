import { memo, useState, type KeyboardEvent } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { TableCell, TableRow } from "@/components/ui/table";
import { getPlaceholderRegex } from "@/lib/constants";
import { buildHighlightedNodes } from "@/lib/highlight-utils";
import { cn } from "@/lib/utils";
import type { Api } from "./api";
import { Changed } from "./Changed";
import { useExplain, useNumber } from "./format";
import { CURRENT_ROW, DetailRow } from "./PageTable";
import { StateMark } from "./StateMark";
import type { Line, Neighbor, Status } from "./types";
import { shown, type Draft } from "./useDrafts";

/** Number, file, text of the game, translation, state. */
const COLUMNS = 5;

interface LineRowProps {
  api: Api;
  status: Status;
  line: Line;
  draft: Draft | undefined;
  /** The last one edited. */
  isActive: boolean;
  isSaving: boolean;
  error: string | undefined;
  field: (id: string, field: HTMLTextAreaElement | null) => void;
  onFocus: (id: string) => void;
  onType: (line: Line, text: string) => void;
  onDrop: (id: string) => void;
  onSave: (id: string, text: string, expected: string) => Promise<boolean>;
  /** Once what was typed here is saved. */
  onNext: (id: string, saved: Promise<boolean>) => void;
}

/** Drawn again only when one of its values changes: a page holds up to 200. */
export const LineRow = memo(function LineRow(props: LineRowProps) {
  const { api, status, line, draft, isActive, isSaving, error } = props;
  const { field, onFocus, onType, onDrop, onSave, onNext } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const [isAround, setAround] = useState(false);
  const saved = shown(line.target);
  const text = draft?.text ?? saved;
  const isDirty = text !== saved;
  // Written elsewhere since the typing began (WB-D6): both are shown.
  const isChanged = isDirty && draft?.base !== line.target;
  const verdict = isDirty ? undefined : line.verdict;

  const save = () =>
    isDirty
      ? onSave(line.id, text, draft?.base ?? line.target)
      : Promise.resolve(true);
  const onKeyDown = (event: KeyboardEvent) => {
    // A Japanese input method takes these keys for itself. Safari has already
    // ended the composition: it only leaves this code.
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      if (isChanged || isSaving) return;
      onNext(line.id, save());
    } else if (event.key === "Escape" && draft) {
      event.preventDefault();
      onDrop(line.id);
    }
  };

  // An empty translation needs no other reason than its state.
  const reasons = line.target && verdict ? verdict.reasons : [];
  const hasDetails =
    isChanged || error !== undefined || reasons.length > 0 || isAround;
  const color = isActive ? CURRENT_ROW : "hover:bg-transparent";

  return (
    <>
      <TableRow
        role="row"
        data-line={line.id}
        data-active={isActive || undefined}
        className={cn(
          "grid grid-cols-[auto_1fr_auto] items-center max-md:px-3 max-md:py-1.5 md:table-row",
          hasDetails && "border-b-0",
          color,
        )}
      >
        <TableCell
          role="cell"
          className="text-xs text-muted-foreground tabular-nums max-md:p-0 max-md:pr-3 md:py-1 md:align-top"
        >
          <span className="md:hidden">{t("columns.number")} </span>
          {number(line.number)}
        </TableCell>
        <TableCell
          role="cell"
          className="text-xs text-muted-foreground max-md:flex max-md:min-w-0 max-md:flex-wrap max-md:items-center max-md:gap-x-2 max-md:p-0 md:py-1 md:align-top"
        >
          <span className="text-safe block">{line.file}</span>
          <Button
            variant="link"
            size="xs"
            className="min-h-6 px-0 font-normal text-muted-foreground"
            aria-expanded={isAround}
            onClick={() => setAround(!isAround)}
          >
            {t("around")}
          </Button>
        </TableCell>
        <TableCell
          role="cell"
          className="max-md:order-1 max-md:col-span-3 max-md:px-0 md:py-1 md:align-top"
        >
          <p
            lang={status.sourceLang}
            className="text-safe text-base whitespace-pre-wrap"
          >
            {line.speaker && (
              <Badge variant="secondary" className="mr-2 align-middle">
                {line.speaker}
              </Badge>
            )}
            {buildHighlightedNodes(
              shown(line.source),
              [],
              getPlaceholderRegex(status.engine),
            )}
          </p>
        </TableCell>
        <TableCell
          role="cell"
          className="max-md:order-1 max-md:col-span-3 max-md:p-0 md:py-1 md:align-top"
        >
          <textarea
            ref={(element) => field(line.id, element)}
            lang={status.targetLang}
            aria-label={t("translationOf", { source: line.source })}
            // Without a text, there is nothing wrong yet.
            aria-invalid={!!line.target && verdict?.kind === "toCorrect"}
            className="field-sizing-content block w-full resize-none rounded-lg border border-input bg-card px-2 py-1 text-base font-medium aria-invalid:border-destructive dark:bg-input/30"
            rows={lineCount(text)}
            value={text}
            onFocus={() => onFocus(line.id)}
            onChange={(event) => onType(line, event.target.value)}
            onKeyDown={onKeyDown}
          />
        </TableCell>
        <TableCell role="cell" className="max-md:p-0 md:py-1 md:align-top">
          {isSaving ? (
            t("saving")
          ) : isDirty && !isChanged ? (
            <div className="flex flex-wrap gap-1">
              <Button size="xs" className="min-h-6" onClick={save}>
                {t("save")}
              </Button>
              <Button
                size="xs"
                variant="outline"
                className="min-h-6"
                onClick={() => onDrop(line.id)}
              >
                {t("dropDraft")}
              </Button>
            </div>
          ) : (
            <LineState line={line} isDirty={isDirty} />
          )}
        </TableCell>
      </TableRow>
      {hasDetails && (
        <DetailRow columns={COLUMNS} className={color}>
          {isChanged && (
            <Changed
              title={t("changed")}
              text={saved}
              lang={status.targetLang}
              isSaving={isSaving}
              keep={() => void onSave(line.id, text, line.target)}
              drop={() => onDrop(line.id)}
            />
          )}
          {error && (
            <p role="alert" className="text-destructive">
              {error}
            </p>
          )}
          {reasons.length > 0 && (
            <ul>
              {reasons.map((reason) => (
                <li
                  key={reason}
                  className={cn(
                    "text-safe",
                    verdict?.kind === "toCorrect" && "text-destructive",
                  )}
                >
                  {reason}
                </li>
              ))}
            </ul>
          )}
          {isAround && (
            <Around
              api={api}
              status={status}
              id={line.id}
              source={line.source}
            />
          )}
        </DetailRow>
      )}
    </>
  );
});

/** What is known of the text saved, in one word or two. */
function LineState({ line, isDirty }: { line: Line; isDirty: boolean }) {
  const { t } = useTranslation();
  // Another text was written meanwhile: the choice is under the row.
  if (isDirty) return <span className="text-xs">{t("unsaved")}</span>;
  if (!line.target || line.status === "untranslated") {
    return <StateMark state="untranslated" word={t("states.untranslated")} />;
  }
  switch (line.verdict?.kind) {
    case "toCorrect":
      return <StateMark state="toCorrect" word={t("filters.toCorrect")} />;
    case "pointedOut":
      return <StateMark state="pointedOut" word={t("states.pointedOut")} />;
    case "ok":
      return <StateMark state="good" word={t("states.good")} />;
    // Not checked in this list: nothing says that it is right.
    default:
      return <StateMark state="translated" word={t("states.translated")} />;
  }
}

/** Close enough for a browser that does not fit the field to its text. */
function lineCount(text: string): number {
  return text
    .split("\n")
    .reduce((count, line) => count + 1 + Math.floor(line.length / 70), 0);
}

function Around({
  api,
  status,
  id,
  source,
}: {
  api: Api;
  status: Status;
  id: string;
  source: string;
}) {
  const { t } = useTranslation();
  const explain = useExplain();
  const around = useQuery({
    queryKey: ["around", status.id, id],
    queryFn: ({ signal }) => api.around(status.id, id, signal),
    gcTime: 0,
  });
  if (around.isPending || around.error) {
    return (
      <p className="text-sm text-muted-foreground">
        {around.error ? explain(around.error) : t("loading")}
      </p>
    );
  }
  const { previous, following } = around.data;
  if (previous.length + following.length === 0) {
    return <p className="text-sm text-muted-foreground">{t("aroundNone")}</p>;
  }
  const neighbor = (line: Neighbor, index: number) => (
    <li key={index} className="grid gap-x-6 md:grid-cols-2">
      <span lang={status.sourceLang} className="text-safe">
        {line.speaker && `${line.speaker} : `}
        {line.source}
      </span>
      <span
        lang={line.target ? status.targetLang : undefined}
        className="text-safe text-muted-foreground"
      >
        {line.target ?? t("noTranslation")}
      </span>
    </li>
  );
  return (
    <ol className="grid gap-1.5 rounded-lg border bg-card p-3 text-sm">
      {previous.map(neighbor)}
      <li lang={status.sourceLang} className="text-safe font-semibold">
        ▸ {source}
      </li>
      {following.map(neighbor)}
    </ol>
  );
}
