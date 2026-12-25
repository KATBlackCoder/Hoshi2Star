import { memo, useState, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { TableCell, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";
import { Changed } from "./Changed";
import { useNumber } from "./format";
import { CURRENT_ROW, DetailRow } from "./PageTable";
import { StateMark, type State } from "./StateMark";
import type { Name, Status } from "./types";
import type { Draft } from "./useDrafts";
import { targetOf } from "./useNames";

/** Name, translation, example, lines, state. */
export const COLUMNS = 5;

/** A name has no error of its own: at most, another one contradicts it. */
export type NameState = Exclude<State, "toCorrect">;

interface NameRowProps {
  status: Pick<Status, "sourceLang" | "targetLang">;
  /** Its place on the page: a name may be there twice, on top too. */
  place: string;
  name: Name;
  isLinked: boolean;
  state: NameState;
  /** The last one edited. */
  isActive: boolean;
  draft: Draft | undefined;
  isSaving: boolean;
  error: string | undefined;
  field: (place: string, field: HTMLInputElement | null) => void;
  onFocus: (place: string) => void;
  onType: (name: Name, text: string) => void;
  onDrop: (id: string) => void;
  onSave: (id: string, text: string, expected: string) => Promise<boolean>;
  onRemove: (name: Name) => Promise<boolean>;
  /** Once what was typed here is saved, or the name removed. */
  onNext: (place: string, done: Promise<boolean>) => void;
  /** To the lines translated without it. */
  showLines: (name: Name) => void;
}

/** `リン → Rin · 12 lines`, and what there is to say about it. */
export const NameRow = memo(function NameRow(props: NameRowProps) {
  const { status, place, name, isLinked, state, isActive } = props;
  const {
    draft,
    isSaving,
    error,
    field,
    onFocus,
    onType,
    onDrop,
    onSave,
    onRemove,
    onNext,
    showLines,
  } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const [isRemoving, setRemoving] = useState(false);
  const saved = targetOf(name);
  const text = draft?.text ?? saved;
  const isDirty = text !== saved;
  // Written elsewhere since the typing began (WB-D6): both are shown.
  const isChanged = isDirty && draft?.base !== saved;
  // A name without a translation is one to remove.
  const isBlank = isDirty && text.trim() === "";

  const save = () =>
    isDirty
      ? onSave(name.id, text, draft?.base ?? saved)
      : Promise.resolve(true);
  const onKeyDown = (event: KeyboardEvent) => {
    // For the Japanese input method: see `LineRow`.
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.key === "Enter") {
      event.preventDefault();
      if (isChanged || isBlank || isSaving) return;
      onNext(place, save());
    } else if (event.key === "Escape" && (draft || isRemoving)) {
      event.preventDefault();
      setRemoving(false);
      onDrop(name.id);
    }
  };

  const { linesToRedo = 0, linesProtected = 0 } = name;
  const hasDetails =
    isChanged ||
    isBlank ||
    isRemoving ||
    error !== undefined ||
    linesToRedo + linesProtected > 0;
  const example = name.examples[0];
  const color = isActive ? CURRENT_ROW : "hover:bg-transparent";

  return (
    <>
      <TableRow
        role="row"
        className={cn(
          "grid grid-cols-[1fr_auto] items-center gap-x-3 max-md:px-3 max-md:py-1.5 md:table-row",
          hasDetails && "border-b-0",
          color,
        )}
      >
        <TableCell role="cell" className="max-md:p-0 md:py-1">
          <span className={cn("text-safe block", isLinked && "pl-4")}>
            {isLinked && (
              <span aria-hidden className="-ml-4 text-muted-foreground">
                └{" "}
              </span>
            )}
            <span lang={status.sourceLang} className="text-base">
              {name.source}
            </span>
          </span>
        </TableCell>
        <TableCell
          role="cell"
          className="max-md:order-1 max-md:col-span-2 max-md:p-0 md:py-1"
        >
          <Input
            ref={(element) => field(place, element)}
            lang={status.targetLang}
            aria-label={t("translationOf", { source: name.source })}
            aria-invalid={isBlank}
            autoComplete="off"
            className="bg-card text-base font-medium md:text-base"
            placeholder={t("names.none")}
            value={text}
            onFocus={() => onFocus(place)}
            onChange={(event) => onType(name, event.target.value)}
            onKeyDown={onKeyDown}
          />
        </TableCell>
        <TableCell
          role="cell"
          className="text-xs text-muted-foreground max-md:order-1 max-md:col-span-2 max-md:p-0 max-md:pt-1 md:py-1"
        >
          <span
            lang={status.sourceLang}
            title={example}
            className="text-safe line-clamp-2"
          >
            {example}
          </span>
        </TableCell>
        <TableCell
          role="cell"
          className="text-xs text-muted-foreground tabular-nums max-md:p-0 md:py-1 md:text-right"
        >
          {number(name.lines)}
          <span className="md:hidden">
            {" "}
            {t("names.linesOf", { count: name.lines })}
          </span>
        </TableCell>
        <TableCell
          role="cell"
          className="max-md:order-1 max-md:col-span-2 max-md:p-0 max-md:pt-1 md:py-1"
        >
          {isSaving ? (
            t("saving")
          ) : isChanged ? (
            <span className="text-xs">{t("unsaved")}</span>
          ) : isDirty ? (
            <div className="flex flex-wrap gap-1">
              <Button
                size="xs"
                className="min-h-6"
                disabled={isBlank}
                onClick={save}
              >
                {t("save")}
              </Button>
              <Button
                size="xs"
                variant="outline"
                className="min-h-6"
                onClick={() => onDrop(name.id)}
              >
                {t("dropDraft")}
              </Button>
            </div>
          ) : (
            <div className="flex items-center justify-between gap-2">
              <StateMark state={state} word={t(`names.states.${state}`)} />
              <Button
                size="xs"
                variant="ghost"
                className="min-h-6 font-normal text-muted-foreground max-md:px-0"
                aria-label={t("names.removeOne", { source: name.source })}
                aria-expanded={isRemoving}
                onClick={() => setRemoving(!isRemoving)}
              >
                {t("names.remove")}
              </Button>
            </div>
          )}
        </TableCell>
      </TableRow>
      {hasDetails && (
        <DetailRow columns={COLUMNS} indent="md:pl-63" className={color}>
          {isChanged && (
            <Changed
              title={t("names.changed")}
              text={saved}
              lang={status.targetLang}
              isSaving={isSaving}
              keep={() => void onSave(name.id, text, saved)}
              drop={() => onDrop(name.id)}
            />
          )}
          {isBlank && <p role="alert">{t("names.blank")}</p>}
          {error && !isChanged && (
            <p role="alert" className="text-destructive">
              {error}
            </p>
          )}
          {isRemoving && !isDirty && (
            <div role="alert" className="grid gap-1.5 rounded-lg border p-2">
              <p className="text-safe">
                {t("names.removing", { source: name.source })}
              </p>
              <div className="flex flex-wrap gap-2">
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => setRemoving(false)}
                >
                  {t("names.keep")}
                </Button>
                <Button
                  size="sm"
                  variant="destructive"
                  disabled={isSaving}
                  onClick={() => {
                    setRemoving(false);
                    onNext(place, onRemove(name));
                  }}
                >
                  {t("names.removeAll")}
                </Button>
              </div>
            </div>
          )}
          {linesToRedo > 0 && (
            <p className="flex flex-wrap items-center gap-x-2">
              {t("names.toRedo", {
                count: linesToRedo,
                number: number(linesToRedo),
              })}
              <Button
                variant="link"
                size="sm"
                className="px-0"
                onClick={() => showLines(name)}
              >
                {t("names.showLines")}
              </Button>
            </p>
          )}
          {linesProtected > 0 && (
            <p className="text-muted-foreground">
              {t("names.protected", {
                count: linesProtected,
                number: number(linesProtected),
              })}
            </p>
          )}
        </DetailRow>
      )}
    </>
  );
});
