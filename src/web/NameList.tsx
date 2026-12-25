import {
  Fragment,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { useExplain, useNumber } from "./format";
import { COLUMNS, NameRow, type NameState } from "./NameRow";
import { PageTable } from "./PageTable";
import { merged } from "./rows";
import type { Name, Names, Status } from "./types";
import type { Drafts } from "./useDrafts";
import { targetOf, type NamesState } from "./useNames";

interface NameListProps {
  status: Status;
  /** The names of this page, once read. */
  found: Names | undefined;
  /** Whether those that contradict each other are shown here. */
  withPairs: boolean;
  isLoading: boolean;
  error: Error | null;
  retry: () => void;
  /** What to say without any name. */
  empty: string;
  /** Whether to go to the first field. */
  isFocused: boolean;
  drafts: Drafts;
  names: NamesState;
  /** To the page after, if there is one. */
  next: (() => void) | undefined;
  showLines: (name: Name) => void;
}

interface Row {
  /** A name may be there twice: on top, and in the list. */
  place: string;
  name: Name;
  isLinked: boolean;
}

/** Each name held by others, then these: only once, whatever the pairs. */
function pairRows(pairs: Names["contradictions"]): Row[] {
  const groups = new Map<string, Name[]>();
  for (const { name, inside } of pairs) {
    const group = groups.get(inside.id) ?? [inside];
    groups.set(inside.id, [...group, name]);
  }
  return [...groups].flatMap(([id, names]) =>
    names.map((name, index) => ({
      place: `pair ${id} ${name.id}`,
      name,
      isLinked: index > 0,
    })),
  );
}

/** One page of names, those that contradict each other on top. */
export function NameList(props: NameListProps) {
  const { status, found, isLoading, error, retry, empty, next } = props;
  const { drafts, names, showLines } = props;
  const { t } = useTranslation();
  const explain = useExplain();
  const number = useNumber();
  const projectId = status.id;
  const box = useRef<HTMLDivElement>(null);

  // One removed elsewhere stays there as long as it is being corrected.
  const [kept, setKept] = useState<{ from?: Name[]; names: Name[] }>({
    names: [],
  });
  if (found && found.terms !== kept.from) {
    const isEdited = (id: string) => !!drafts.get(id);
    setKept({
      from: found.terms,
      names: merged(kept.names, found.terms, isEdited),
    });
  }
  const onTop = props.withPairs ? found?.contradictions : undefined;
  const top = useMemo(() => pairRows(onTop ?? []), [onTop]);
  const list = useMemo(
    () =>
      kept.names.map((name) => ({
        place: name.id,
        name,
        isLinked: !!name.linkedTo,
      })),
    [kept.names],
  );

  const fields = useRef(new Map<string, HTMLInputElement>());
  const field = useCallback((place: string, field: HTMLInputElement | null) => {
    if (field) fields.current.set(place, field);
    else fields.current.delete(place);
  }, []);
  const isLoaded = list.length > 0;
  const isStarted = useRef(false);
  const { isFocused } = props;
  useEffect(() => {
    if (!isLoaded || isStarted.current) return;
    isStarted.current = true;
    const [first] = fields.current.values();
    if (isFocused) first?.focus();
  }, [isLoaded, isFocused]);

  // The names of the top go once they agree, maybe under the cursor: it then
  // moves to the next one that is left.
  const places = useMemo(
    () => [...top, ...list].map((row) => row.place),
    [top, list],
  );
  const [active, setActive] = useState<string | null>(null);
  const focused = useRef<string | null>(null);
  const shown = useRef<string[]>([]);
  useEffect(() => {
    const before = shown.current;
    shown.current = places;
    const place = focused.current;
    if (!place || fields.current.has(place)) return;
    focused.current = null;
    if (document.activeElement !== document.body) return;
    const after = before.slice(before.indexOf(place));
    const next = after.find((place) => fields.current.has(place));
    if (next) fields.current.get(next)?.focus();
  }, [places]);
  const onFocus = useCallback((place: string) => {
    focused.current = place;
    setActive(place);
  }, []);

  const { type, drop } = drafts;
  const { save, remove, fail } = names;
  const onType = useCallback(
    (name: Name, text: string) =>
      type(projectId, { id: name.id, target: targetOf(name) }, text),
    [type, projectId],
  );
  const onDrop = useCallback(
    (id: string) => {
      drop(id);
      fail(id, null);
    },
    [drop, fail],
  );
  const onSave = useCallback(
    (id: string, text: string, expected: string) =>
      save(projectId, id, text, expected),
    [save, projectId],
  );
  const onRemove = useCallback(
    (name: Name) => remove(projectId, name),
    [remove, projectId],
  );
  const onNext = useCallback(
    (place: string, done: Promise<boolean>) => {
      const below = places[places.indexOf(place) + 1];
      if (below) fields.current.get(below)?.focus();
      // A refusal has to be seen: the name is left only once it is saved.
      else if (next) void done.then((isDone) => isDone && next());
    },
    [places, next],
  );

  const pairs = found?.contradictions ?? [];
  const contradictory = new Set(
    pairs.flatMap(({ name, inside }) => [name.id, inside.id]),
  );
  // The others are only counted: a name may be one of them.
  const areAllKnown = pairs.length >= (found?.contradictory ?? 0);
  const stateOf = (name: Name): NameState =>
    !name.target
      ? "untranslated"
      : contradictory.has(name.id)
        ? "pointedOut"
        : areAllKnown
          ? "good"
          : "translated";

  const rows = (rows: Row[]) =>
    rows.map(({ place, name, isLinked }) => (
      <NameRow
        key={place}
        status={status}
        place={place}
        name={name}
        isLinked={isLinked}
        state={stateOf(name)}
        isActive={place === active}
        draft={drafts.get(name.id)}
        isSaving={names.saving.has(name.id)}
        error={names.errors.get(name.id)}
        field={field}
        onFocus={onFocus}
        onType={onType}
        onDrop={onDrop}
        onSave={onSave}
        onRemove={onRemove}
        onNext={onNext}
        showLines={showLines}
      />
    ));
  const hidden = (found?.contradictory ?? 0) - (onTop?.length ?? 0);
  return (
    <PageTable
      label={t("screens.names")}
      columns={[
        { name: t("names.source"), width: "w-60" },
        { name: t("columns.target") },
        { name: t("names.example") },
        { name: t("names.lines"), width: "w-20 md:text-right" },
        { name: t("columns.state"), width: "w-48" },
      ]}
      isBusy={isLoading}
      box={box}
      message={
        isLoaded || top.length > 0 ? null : error ? (
          <div role="alert" className="flex items-center gap-3 p-6">
            <p>{t("names.failed", { message: explain(error) })}</p>
            <Button variant="outline" onClick={retry}>
              {t("retry")}
            </Button>
          </div>
        ) : (
          <p className="p-6 text-muted-foreground">
            {isLoading ? t("loading") : empty}
          </p>
        )
      }
    >
      {top.length > 0 && (
        <Fragment key="pairs">
          <Title
            title={t("names.contradict")}
            about={
              t("names.contradictAbout") +
              (hidden > 0 && props.withPairs
                ? ` ${t("names.contradictMore", { number: number(hidden) })}`
                : "")
            }
          />
          {rows(top)}
          <Title title={t("names.all")} />
        </Fragment>
      )}
      {rows(list)}
    </PageTable>
  );
}

function Title({ title, about }: { title: string; about?: string }) {
  return (
    <tr role="row" className="block border-b bg-star/15 md:table-row">
      <th
        role="rowheader"
        scope="rowgroup"
        colSpan={COLUMNS}
        className="block px-3 py-2 text-left font-normal md:table-cell"
      >
        <span className="font-semibold">{title}</span>
        {about && <span className="block text-sm">{about}</span>}
      </th>
    </tr>
  );
}
