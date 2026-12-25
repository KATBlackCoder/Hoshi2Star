import { useState, type FormEvent } from "react";
import { useMutation } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ApiError } from "./api";
import { useExplain } from "./format";
import type { Status } from "./types";
import type { Drafts, NewName } from "./useDrafts";
import type { NamesState } from "./useNames";

/** Add a name. What is typed stays there from screen to screen. */
export function NameForm({
  status,
  drafts,
  names,
  find,
  close,
}: {
  status: Status;
  drafts: Drafts;
  names: NamesState;
  /** Show a name of the list. */
  find: (source: string) => void;
  close: () => void;
}) {
  const { t } = useTranslation();
  const explain = useExplain();
  const { source, target } = drafts.newName(status.id);
  const [isComplete, setComplete] = useState(true);
  const adding = useMutation({
    mutationFn: (name: NewName) =>
      names.add(status.id, name.source, name.target),
    networkMode: "always",
    onSuccess: (term) => {
      drafts.typeNew(status.id, null);
      // One that no line holds is not in the list.
      if (term.lines > 0) find(term.source);
      close();
    },
  });
  const { error } = adding;
  const known =
    error instanceof ApiError && error.code === "term_known"
      ? error.details?.source
      : undefined;
  const type = (change: Partial<NewName>) => {
    adding.reset();
    setComplete(true);
    drafts.typeNew(status.id, { source, target, ...change });
  };
  // A Japanese input method takes Enter for itself: the browser then sends no
  // form, except Safari, whose key only leaves this code.
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (adding.isPending) return;
    if (!source.trim() || !target.trim()) return setComplete(false);
    adding.mutate({ source, target });
  };
  return (
    <form
      aria-label={t("names.add")}
      className="grid gap-2 border-b bg-card px-4 py-3 text-sm"
      onSubmit={submit}
      onKeyDown={(event) => {
        if (event.nativeEvent.isComposing || event.keyCode === 229) {
          if (event.key === "Enter") event.preventDefault();
        } else if (event.key === "Escape") {
          drafts.typeNew(status.id, null);
          close();
        }
      }}
    >
      <div className="flex flex-wrap items-end gap-2">
        <label className="grid min-w-40 flex-1 gap-1 sm:max-w-xs">
          {t("names.newSource")}
          <Input
            autoFocus
            lang={status.sourceLang}
            autoComplete="off"
            value={source}
            onChange={(event) => type({ source: event.target.value })}
          />
        </label>
        <label className="grid min-w-40 flex-1 gap-1 sm:max-w-xs">
          {t("columns.target")}
          <Input
            lang={status.targetLang}
            autoComplete="off"
            value={target}
            onChange={(event) => type({ target: event.target.value })}
          />
        </label>
        <Button type="submit" disabled={adding.isPending}>
          {t(adding.isPending ? "saving" : "names.addThis")}
        </Button>
        <Button
          type="button"
          variant="ghost"
          onClick={() => {
            drafts.typeNew(status.id, null);
            close();
          }}
        >
          {t("dropDraft")}
        </Button>
      </div>
      {(error || !isComplete) && (
        <p role="alert" className="text-safe flex flex-wrap items-center gap-2">
          {error ? explain(error) : t("names.both")}
          {known && (
            <Button
              type="button"
              size="sm"
              variant="outline"
              onClick={() => find(known)}
            >
              {t("names.showIt")}
            </Button>
          )}
        </p>
      )}
    </form>
  );
}
