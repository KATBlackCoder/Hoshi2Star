import { useCallback, useMemo, useState } from "react";
import type { Line } from "./types";

/** A text typed and not saved. */
export interface Draft {
  projectId: string;
  text: string;
  /** What the line held when the typing began: nothing else is replaced. */
  base: string;
}

/** A text as the page edits it: a field has only one kind of line break. */
export function shown(text: string): string {
  return text.replace(/\r\n/g, "\n");
}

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
  const type = useCallback((projectId: string, line: Line, text: string) => {
    setAll((all) => {
      const next = new Map(all);
      const base = all.get(line.id)?.base ?? line.target;
      if (text === shown(line.target)) next.delete(line.id);
      else next.set(line.id, { projectId, text, base });
      return next;
    });
  }, []);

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

  return useMemo(
    () => ({
      get: (id: string) => all.get(id),
      count: all.size,
      countOf: (projectId: string) =>
        [...all.values()].filter((draft) => draft.projectId === projectId)
          .length,
      type,
      drop,
      settle,
    }),
    [all, type, drop, settle],
  );
}

export type Drafts = ReturnType<typeof useDrafts>;
