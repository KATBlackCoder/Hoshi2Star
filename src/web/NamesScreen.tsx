import { useCallback, useEffect, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Api } from "./api";
import { useNumber } from "./format";
import { NameForm } from "./NameForm";
import { NameList } from "./NameList";
import { Pager } from "./Pager";
import { pageStart } from "./rows";
import type { Name, Session, Status } from "./types";
import type { Drafts } from "./useDrafts";
import type { NamesState } from "./useNames";

interface NamesScreenProps {
  api: Api;
  status: Status;
  drafts: Drafts;
  names: NamesState;
  /** The entries of the terminal. */
  entries: Session["names"];
  /** Names per page. */
  size: number;
  resize: (size: number) => void;
  /** Those translated without a name. */
  showLines: (name: Name) => void;
}

/** The names of the game (WB-D8): a short list, where each one is corrected
 * once. */
export function NamesScreen(props: NamesScreenProps) {
  const { api, status, drafts, names, entries, size, resize } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const [asked, setAsked] = useState({
    search: "",
    offset: 0,
    /** Goes up with each page: its names are then new ones. */
    round: 0,
    /** Not while the user is typing a search. */
    isFocused: true,
  });
  const [typed, setTyped] = useState("");
  const { newName } = drafts;
  const [isAdding, setAdding] = useState(
    () => !!(newName(status.id).source || newName(status.id).target),
  );
  const { search, offset, round } = asked;
  const { forget } = names;
  useEffect(() => forget, [forget]);

  const list = useQuery({
    queryKey: ["names", status.id, { search, offset, size, busy: status.busy }],
    queryFn: ({ signal }) =>
      api.names(status.id, { search, offset, limit: size }, signal),
    // Back from the terminal, or from another tab.
    refetchOnWindowFocus: "always",
    placeholderData: (last) => last,
  });

  const turn = useCallback((offset: number) => {
    setAsked((asked) => ({
      ...asked,
      offset,
      round: asked.round + 1,
      isFocused: true,
    }));
  }, []);
  const look = useCallback((search: string) => {
    setAsked((asked) =>
      asked.search === search
        ? asked
        : { search, offset: 0, round: asked.round + 1, isFocused: false },
    );
  }, []);
  // Once the typing pauses.
  useEffect(() => {
    const timer = setTimeout(() => look(typed), 300);
    return () => clearTimeout(timer);
  }, [typed, look]);
  const find = (text: string) => {
    setTyped(text);
    look(text);
  };

  const { data } = list;
  const total = data?.total ?? 0;
  const count = data?.terms.length ?? 0;
  const end = offset + count;
  const lastPage = pageStart(total - 1, size);
  // The names of the last page were all removed.
  if (!list.isPlaceholderData && data && !count && offset > 0) turn(lastPage);

  // No name at all: what looks for them is in the terminal.
  const isEmpty = !!data && !search && total === 0;
  return (
    <main className="flex min-h-0 flex-1 flex-col">
      <h1 className="sr-only">{t("screens.names")}</h1>
      <div className="flex flex-wrap items-center gap-2 border-b px-4 py-2">
        <Input
          type="search"
          className="min-w-40 flex-1 sm:max-w-sm"
          aria-label={t("names.search")}
          placeholder={t("names.search")}
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
        <Button
          variant="outline"
          aria-expanded={isAdding}
          onClick={() => setAdding(!isAdding)}
        >
          {t("names.add")}
        </Button>
        <p className="text-sm text-muted-foreground">{t("names.scope")}</p>
      </div>
      {isAdding && (
        <NameForm
          status={status}
          drafts={drafts}
          names={names}
          find={find}
          close={() => setAdding(false)}
        />
      )}
      {status.busy && (
        <p role="status" className="border-b bg-star/15 px-4 py-2 text-sm">
          {t("names.busy")}
        </p>
      )}
      <NameList
        key={round}
        status={status}
        found={list.isPlaceholderData ? undefined : data}
        withPairs={offset === 0}
        isLoading={list.isFetching}
        error={list.error}
        retry={() => void list.refetch()}
        empty={
          search
            ? t("names.notFound")
            : t(data?.scanned ? "names.noName" : "names.notScanned", {
                scan: entries.scan,
              })
        }
        isFocused={asked.isFocused}
        drafts={drafts}
        names={names}
        next={end < total ? () => turn(end) : undefined}
        showLines={props.showLines}
      />
      {!isEmpty && (
        <div className="flex flex-wrap items-center gap-x-6 gap-y-2 border-t px-4 py-2 text-sm">
          <p className="min-w-0 flex-1 tabular-nums">
            {total > 0 &&
              t("names.range", {
                first: number(Math.min(offset + 1, total)),
                last: number(end),
                total: number(total),
              })}
            {!!data?.untranslated &&
              ` · ${t("names.untranslated", {
                count: data.untranslated,
                number: number(data.untranslated),
              })}`}
          </p>
          <Pager
            page={Math.ceil(offset / size) + 1}
            pages={Math.max(1, Math.ceil(total / size))}
            size={size}
            previous={
              offset > 0 ? () => turn(Math.max(0, offset - size)) : undefined
            }
            next={end < total ? () => turn(end) : undefined}
            // Too far leads to the last one.
            go={(page) => turn(Math.min((page - 1) * size, lastPage))}
            resize={(size) => {
              turn(pageStart(offset, size));
              resize(size);
            }}
          />
        </div>
      )}
      <Bar {...props} toRedo={data?.linesToRedo ?? 0} />
    </main>
  );
}

/** What was just done, and what the terminal will ask about. */
function Bar(props: NamesScreenProps & { toRedo: number }) {
  const { status, drafts, names, entries, toRedo } = props;
  const { t } = useTranslation();
  const number = useNumber();
  const last = names.last?.projectId === status.id ? names.last : null;
  const isWaiting =
    status.waiting?.projectId === status.id &&
    status.waiting.screen === "names";
  const said = () => {
    if (!last) return t("names.keys");
    const { source, target, lines } = last.name;
    if (last.what === "removed") return t("names.removed", { source });
    if (lines === 0) return t("names.nowhere", { source });
    const values = { source, target, number: number(lines), count: lines };
    return t("names.saved", values);
  };
  return (
    <div className="flex flex-wrap items-center gap-x-6 gap-y-1 border-t bg-card px-4 py-1 text-sm sm:min-h-12">
      <p
        role="status"
        className={
          last
            ? "text-safe min-w-0 flex-1 max-sm:basis-full sm:min-w-72"
            : "min-w-72 flex-1 text-muted-foreground max-sm:hidden"
        }
      >
        {said()}
      </p>
      {drafts.count > 0 && (
        <span>{t("unsavedCount", { count: drafts.count })}</span>
      )}
      <p role="status" className="font-medium">
        {toRedo > 0
          ? t(isWaiting ? "names.askedNow" : "names.askedLater", {
              count: toRedo,
              number: number(toRedo),
              entry: entries.names,
            })
          : isWaiting && t("names.backToTerminal")}
      </p>
    </div>
  );
}
