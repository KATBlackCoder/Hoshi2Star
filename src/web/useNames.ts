import { useCallback, useMemo, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { ApiError, type Api } from "./api";
import { useExplain } from "./format";
import type { Name, Names } from "./types";
import type { Drafts } from "./useDrafts";

/** What was last done with a name. */
export interface Named {
  projectId: string;
  what: "saved" | "added" | "removed";
  name: Name;
}

/** The translation of a name, as a field holds it. */
export const targetOf = ({ target }: Pick<Name, "target">) => target ?? "";

/** Correct, add and remove names, one after the other. */
export function useNames(api: Api, drafts: Drafts) {
  const explain = useExplain();
  const client = useQueryClient();
  const [saving, setSaving] = useState<ReadonlySet<string>>(new Set());
  const [errors, setErrors] = useState<ReadonlyMap<string, string>>(new Map());
  const [last, setLast] = useState<Named | null>(null);
  const [count, setCount] = useState(0);
  const queue = useRef<Promise<unknown>>(Promise.resolve());

  /** Show at once what became of a name, and not what an earlier reading
   * brings back. */
  const show = useCallback(
    async (
      projectId: string,
      id: string,
      change: (name: Name) => Name | null,
    ) => {
      const queryKey = ["names", projectId];
      await client.cancelQueries({ queryKey });
      const all = (names: Name[]) =>
        names.flatMap((name) => (name.id === id ? (change(name) ?? []) : name));
      client.setQueriesData<Names>({ queryKey }, (names) =>
        names
          ? {
              ...names,
              terms: all(names.terms),
              contradictions: names.contradictions.flatMap((pair) => {
                const [name, inside] = all([pair.name, pair.inside]);
                return inside ? [{ name, inside }] : [];
              }),
            }
          : names,
      );
    },
    [client],
  );

  const written = useCallback(
    (named: Named) => {
      setLast(named);
      setCount((count) => count + 1);
      const { projectId } = named;
      void client.invalidateQueries({ queryKey: ["names", projectId] });
    },
    [client],
  );

  const fail = useCallback((id: string, message: string | null) => {
    setErrors((errors) => {
      if (message === null && !errors.has(id)) return errors;
      const next = new Map(errors);
      if (message === null) next.delete(id);
      else next.set(id, message);
      return next;
    });
  }, []);

  /** Whether it was done: if not, it says why. */
  const run = useCallback(
    (
      projectId: string,
      id: string,
      work: () => Promise<void>,
    ): Promise<boolean> => {
      setSaving((saving) => new Set(saving).add(id));
      fail(id, null);
      const done = queue.current.then(async () => {
        let isDone = false;
        try {
          await work();
          isDone = true;
        } catch (error) {
          const target =
            error instanceof ApiError && error.code === "term_changed"
              ? error.details?.target
              : undefined;
          // The name then shows both texts, and lets the user choose.
          if (target !== undefined) {
            await show(projectId, id, (name) => ({ ...name, target }));
          }
          fail(id, explain(error));
        }
        setSaving((saving) => {
          const next = new Set(saving);
          next.delete(id);
          return next;
        });
        return isDone;
      });
      queue.current = done;
      return done;
    },
    [explain, fail, show],
  );

  const { settle, drop } = drafts;
  const save = useCallback(
    (projectId: string, id: string, text: string, expected: string) =>
      run(projectId, id, async () => {
        const { term } = await api.correctName(
          projectId,
          id,
          text,
          expected === "" ? null : expected,
        );
        await show(projectId, id, (name) => ({ ...name, ...term }));
        settle(id, text, targetOf(term));
        written({ projectId, what: "saved", name: term });
      }),
    [api, run, settle, show, written],
  );

  const remove = useCallback(
    (projectId: string, name: Name) =>
      run(projectId, name.id, async () => {
        await api.removeName(projectId, name.id, name.target);
        drop(name.id);
        await show(projectId, name.id, () => null);
        written({ projectId, what: "removed", name });
      }),
    [api, drop, run, show, written],
  );

  /** What was done last is said once: not again on coming back. */
  const forget = useCallback(() => setLast(null), []);

  /** The name added, or what prevents it. */
  const add = useCallback(
    async (projectId: string, source: string, target: string) => {
      const { term } = await api.addName(projectId, source, target);
      written({ projectId, what: "added", name: term });
      return term;
    },
    [api, written],
  );

  return useMemo(
    () => ({ saving, errors, last, count, save, remove, add, fail, forget }),
    [saving, errors, last, count, save, remove, add, fail, forget],
  );
}

export type NamesState = ReturnType<typeof useNames>;
