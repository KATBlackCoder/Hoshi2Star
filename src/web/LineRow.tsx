import { useState, type KeyboardEvent } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { getPlaceholderRegex } from "@/lib/constants";
import { buildHighlightedNodes } from "@/lib/highlight-utils";
import type { Api } from "./api";
import { useExplain } from "./format";
import type { Line, Neighbor, Status, Verdict } from "./types";
import { shown, type Draft } from "./useDrafts";

interface LineRowProps {
  api: Api;
  status: Status;
  line: Line;
  draft: Draft | undefined;
  isSaving: boolean;
  error: string | undefined;
  field: (field: HTMLTextAreaElement | null) => void;
  onFocus: () => void;
  onType: (text: string) => void;
  onDrop: () => void;
  onSave: (text: string, expected: string) => Promise<boolean>;
  /** Once what was typed here is saved. */
  onNext: (saved: Promise<boolean>) => void;
}

export function LineRow(props: LineRowProps) {
  const { api, status, line, draft, isSaving, error } = props;
  const { field, onFocus, onType, onDrop, onSave, onNext } = props;
  const { t } = useTranslation();
  const [isAround, setAround] = useState(false);
  const saved = shown(line.target);
  const text = draft?.text ?? saved;
  const isDirty = text !== saved;
  // Written elsewhere since the typing began (WB-D6): both are shown.
  const isChanged = isDirty && draft?.base !== line.target;
  const rows = Math.max(...[line.source, text].map((of) => lineCount(of)));

  const save = () =>
    isDirty ? onSave(text, draft?.base ?? line.target) : Promise.resolve(true);
  const onKeyDown = (event: KeyboardEvent) => {
    // A Japanese input method takes these keys for itself. Safari has already
    // ended the composition: it only leaves this code.
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      if (isChanged || isSaving) return;
      onNext(save());
    } else if (event.key === "Escape" && draft) {
      event.preventDefault();
      onDrop();
    }
  };

  return (
    <li className="grid gap-x-6 gap-y-2 px-4 py-3 focus-within:bg-accent/40 md:grid-cols-2">
      <div className="min-w-0">
        <div className="mb-1 flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground">
          {line.speaker && <Badge variant="secondary">{line.speaker}</Badge>}
          <span className="text-safe">{line.file}</span>
          <Button
            variant="link"
            size="xs"
            className="min-h-6"
            aria-expanded={isAround}
            onClick={() => setAround(!isAround)}
          >
            {t("around")}
          </Button>
        </div>
        <p lang={status.sourceLang} className="text-safe whitespace-pre-wrap">
          {buildHighlightedNodes(
            shown(line.source),
            [],
            getPlaceholderRegex(status.engine),
          )}
        </p>
      </div>
      <div className="grid min-w-0 content-start gap-1.5">
        <textarea
          ref={field}
          lang={status.targetLang}
          aria-label={t("translationOf", { source: line.source })}
          aria-invalid={line.verdict?.kind === "toCorrect" && !isDirty}
          className="field-sizing-content w-full resize-none rounded-lg border border-input bg-background px-2.5 py-2 aria-invalid:border-destructive dark:bg-input/30"
          rows={rows}
          value={text}
          onFocus={onFocus}
          onChange={(event) => onType(event.target.value)}
          onKeyDown={onKeyDown}
        />
        {isChanged && (
          <div role="alert" className="grid gap-1.5 rounded-lg border p-2">
            <p className="text-sm font-medium">{t("changed")}</p>
            <p
              lang={status.targetLang}
              className="text-safe whitespace-pre-wrap"
            >
              {saved || t("changedEmpty")}
            </p>
            <div className="flex flex-wrap gap-2">
              <Button
                size="sm"
                variant="outline"
                disabled={isSaving}
                onClick={() => onSave(text, line.target)}
              >
                {t("keepMine")}
              </Button>
              <Button size="sm" variant="outline" onClick={onDrop}>
                {t("takeCurrent")}
              </Button>
            </div>
          </div>
        )}
        {isDirty && !isChanged && (
          <div className="flex flex-wrap items-center gap-2 text-sm">
            <span className="text-muted-foreground">
              {t(isSaving ? "saving" : "unsaved")}
            </span>
            {!isSaving && (
              <>
                <Button size="sm" variant="outline" onClick={save}>
                  {t("save")}
                </Button>
                <Button size="sm" variant="ghost" onClick={onDrop}>
                  {t("dropDraft")}
                </Button>
              </>
            )}
          </div>
        )}
        {error && (
          <p role="alert" className="text-sm text-destructive">
            {error}
          </p>
        )}
        {!isDirty && line.verdict && <Reasons verdict={line.verdict} />}
      </div>
      {isAround && (
        <Around api={api} status={status} id={line.id} source={line.source} />
      )}
    </li>
  );
}

/** Close enough for a browser that does not fit the field to its text. */
function lineCount(text: string): number {
  return text
    .split("\n")
    .reduce((count, line) => count + 1 + Math.floor(line.length / 70), 0);
}

/** Why a line is pointed out, in the words of the terminal. */
function Reasons({ verdict }: { verdict: Verdict }) {
  const { t } = useTranslation();
  if (verdict.kind === "ok") return null;
  const isBlocked = verdict.kind === "toCorrect";
  return (
    <div className="flex items-start gap-2 text-sm">
      <Badge variant={isBlocked ? "destructive" : "outline"}>
        {t(isBlocked ? "filters.toCorrect" : "filters.pointedOut")}
      </Badge>
      <ul className="min-w-0">
        {verdict.reasons.map((reason) => (
          <li key={reason} className="text-safe">
            {reason}
          </li>
        ))}
      </ul>
    </div>
  );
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
      <p className="text-sm text-muted-foreground md:col-span-2">
        {around.error ? explain(around.error) : t("loading")}
      </p>
    );
  }
  const { previous, following } = around.data;
  if (previous.length + following.length === 0) {
    return (
      <p className="text-sm text-muted-foreground md:col-span-2">
        {t("aroundNone")}
      </p>
    );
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
    <ol className="grid gap-1.5 rounded-lg border bg-card p-3 text-sm md:col-span-2">
      {previous.map(neighbor)}
      <li lang={status.sourceLang} className="text-safe font-semibold">
        ▸ {source}
      </li>
      {following.map(neighbor)}
    </ol>
  );
}
