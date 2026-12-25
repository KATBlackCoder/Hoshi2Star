import { useCallback, useMemo, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { ApiError, type Api } from "./api";
import { useExplain } from "./format";
import type { Line, Lines } from "./types";
import type { Drafts } from "./useDrafts";

/** What was last written, and whether it can still be undone. */
export interface Written {
  projectId: string;
  line: Line;
  undone: boolean;
  refused: string | null;
}

/** Correct lines one after the other, and undo the last one (WB-D11). */
export function useCorrections(api: Api, drafts: Drafts) {
  const explain = useExplain();
  const client = useQueryClient();
  const [saving, setSaving] = useState<ReadonlySet<string>>(new Set());
  const [errors, setErrors] = useState<ReadonlyMap<string, string>>(new Map());
  /** The last line of each id this page wrote, with its verdict. */
  const [judged, setJudged] = useState<ReadonlyMap<string, Line>>(new Map());
  const [last, setLast] = useState<Written | null>(null);
  const [count, setCount] = useState(0);
  // In order: the server undoes the last correction it received.
  const queue = useRef<Promise<unknown>>(Promise.resolve());

  /** Show `line` at once, and not what an earlier reading brings back. */
  const show = useCallback(
    async (projectId: string, line: Pick<Line, "id" | "target">) => {
      const queryKey = ["texts", projectId];
      await client.cancelQueries({ queryKey });
      client.setQueriesData<Lines>({ queryKey }, (texts) =>
        texts
          ? {
              ...texts,
              lines: texts.lines.map((old) =>
                old.id === line.id ? { ...old, ...line } : old,
              ),
            }
          : texts,
      );
    },
    [client],
  );

  const written = useCallback(
    async (projectId: string, line: Line, undone: boolean) => {
      await show(projectId, line);
      setJudged((judged) => new Map(judged).set(line.id, line));
      setLast({ projectId, line, undone, refused: null });
      setCount((count) => count + 1);
      void client.invalidateQueries({ queryKey: ["status", projectId] });
    },
    [client, show],
  );

  const { settle } = drafts;
  /** Whether the line was written: if not, it says why. */
  const save = useCallback(
    (
      projectId: string,
      id: string,
      text: string,
      expected: string,
    ): Promise<boolean> => {
      setSaving((saving) => new Set(saving).add(id));
      setErrors((errors) => without(errors, id));
      const saved = queue.current.then(async () => {
        let isSaved = false;
        try {
          const { line } = await api.correct(projectId, id, text, expected);
          await written(projectId, line, false);
          settle(id, text, line.target);
          isSaved = true;
        } catch (error) {
          const target =
            error instanceof ApiError && error.code === "segment_changed"
              ? (error.details?.target ?? undefined)
              : undefined;
          // The line then shows both texts, and lets the user choose.
          if (target !== undefined) await show(projectId, { id, target });
          else setErrors((errors) => new Map(errors).set(id, explain(error)));
        }
        setSaving((saving) => {
          const next = new Set(saving);
          next.delete(id);
          return next;
        });
        return isSaved;
      });
      queue.current = saved;
      return saved;
    },
    [api, settle, explain, show, written],
  );

  const undo = useCallback(() => {
    if (!last) return;
    const { projectId, line } = last;
    queue.current = queue.current.then(async () => {
      try {
        const answer = await api.undo(projectId, line.id);
        await written(projectId, answer.line, true);
      } catch (error) {
        setLast({ ...last, refused: explain(error) });
      }
    });
  }, [api, explain, last, written]);

  return useMemo(
    () => ({ saving, errors, judged, last, count, save, undo }),
    [saving, errors, judged, last, count, save, undo],
  );
}

export type Corrections = ReturnType<typeof useCorrections>;

function without<T>(map: ReadonlyMap<string, T>, id: string) {
  if (!map.has(id)) return map;
  const next = new Map(map);
  next.delete(id);
  return next;
}
