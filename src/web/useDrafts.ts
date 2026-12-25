import { useCallback, useMemo, useState } from "react";
/** A text typed and not saved. */
export interface Draft {
  projectId: string;
  text: string;
  /** What the line, or the name, held when the typing began: nothing else is replaced. */
  base: string;
}

/** A text as the page edits it: a field has only one kind of line break. */
export function shown(text: string): string {
  return text.replace(/\r\n/g, "\n");
}

/** A name being added. */
export interface NewName {
  source: string;
  target: string;
}

const NO_NAME: NewName = { source: "", target: "" };

/** The texts not saved, kept while other lines, screens or games are shown. */
export function useDrafts() {
  const [all, setAll] = useState<ReadonlyMap<string, Draft>>(new Map());

  const drop = useCallback((id: string) => {
    setAll((all) => {
      if (!all.has(id)) return all;
      const next = new Map(all);
      next.delete(id);
      return next;
    });
  }, []);
  const type = useCallback(
    (projectId: string, line: { id: string; target: string }, text: string) => {
      setAll((all) => {
        const next = new Map(all);
        const base = all.get(line.id)?.base ?? line.target;
        if (text === shown(line.target)) next.delete(line.id);
        else next.set(line.id, { projectId, text, base });
        return next;
      });
    },
    [],
  );

  /** `saved` was written, and the line holds `target`: what was typed since
   * is another draft. */
  const settle = useCallback((id: string, saved: string, target: string) => {
    setAll((all) => {
      const draft = all.get(id);
      if (!draft) return all;
      const next = new Map(all);
      if (draft.text === saved) next.delete(id);
      else next.set(id, { ...draft, base: target });
      return next;
    });
  }, []);

  /** One by game at most. */
  const [added, setAdded] = useState<ReadonlyMap<string, NewName>>(new Map());
  const typeNew = useCallback((projectId: string, name: NewName | null) => {
    setAdded((added) => {
      const next = new Map(added);
      if (name?.source || name?.target) next.set(projectId, name);
      else next.delete(projectId);
      return next;
    });
  }, []);

  return useMemo(
    () => ({
      get: (id: string) => all.get(id),
      count: all.size + added.size,
      countOf: (projectId: string) =>
        [...all.values()].filter((draft) => draft.projectId === projectId)
          .length + (added.has(projectId) ? 1 : 0),
      type,
      drop,
      settle,
      newName: (projectId: string) => added.get(projectId) ?? NO_NAME,
      typeNew,
    }),
    [all, added, type, drop, settle, typeNew],
  );
}

export type Drafts = ReturnType<typeof useDrafts>;
