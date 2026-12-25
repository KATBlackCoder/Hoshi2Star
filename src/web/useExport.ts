import { useCallback, useEffect, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { ApiError, refusal, type Api } from "./api";
import type { Exported, Status } from "./types";
import type { Drafts } from "./useDrafts";

type Ended = { done: Exported } | { error: unknown };

type Step =
  /** Some texts are not saved: export without them? */
  | { name: "asking" }
  /** Asked for here, or by a tab since closed or loaded again. */
  | { name: "running"; isOurs: boolean }
  /** `written`: the corrections of this page it knows about. */
  | { name: "ended"; ended: Ended; written: number };

/**
 * The export of the game shown (WB-D17). It goes on without its tab: its end
 * is then read from the status.
 */
export function useExport(
  api: Api,
  projectId: string | null,
  status: Status | undefined,
  written: number,
  drafts: Drafts,
) {
  const client = useQueryClient();
  const [steps, setSteps] = useState<ReadonlyMap<string, Step>>(new Map());
  const show = useCallback((projectId: string, step: Step | null) => {
    setSteps((steps) => {
      const next = new Map(steps);
      if (step) next.set(projectId, step);
      else next.delete(projectId);
      return next;
    });
  }, []);
  const writtenNow = useRef(written);
  useEffect(() => {
    writtenNow.current = written;
  }, [written]);

  const unsaved = projectId ? drafts.countOf(projectId) : 0;
  let step = (projectId && steps.get(projectId)) || null;
  // A zip made before a correction is no longer the one of the game.
  if (step?.name === "ended" && step.written !== written) step = null;
  if (step?.name === "asking" && unsaved === 0) step = null;

  const known = status?.id === projectId ? status?.export : null;
  if (projectId && known) {
    if (known.running && step?.name !== "running") {
      show(projectId, { name: "running", isOurs: false });
    } else if (known.answer && step?.name === "running" && !step.isOurs) {
      const { answer } = known;
      const ended =
        "error" in answer ? { error: refusal(409, answer) } : { done: answer };
      show(projectId, { name: "ended", ended, written });
    }
  }

  const start = useCallback(async () => {
    if (!projectId) return;
    show(projectId, { name: "running", isOurs: true });
    let ended: Ended;
    try {
      ended = { done: await api.export(projectId) };
    } catch (error) {
      ended = { error };
    }
    // Before its end is shown: an older status still says that it runs.
    await client.invalidateQueries({ queryKey: ["status", projectId] });
    const isElsewhere =
      "error" in ended &&
      ended.error instanceof ApiError &&
      ended.error.code === "export_running";
    show(
      projectId,
      isElsewhere
        ? { name: "running", isOurs: false }
        : { name: "ended", ended, written: writtenNow.current },
    );
  }, [api, client, projectId, show]);

  return {
    step,
    unsaved,
    isRunning: step?.name === "running",
    /** Asks first if some texts are not saved. */
    ask: () => {
      if (projectId && unsaved > 0) show(projectId, { name: "asking" });
      else void start();
    },
    start: () => void start(),
    close: () => projectId && show(projectId, null),
  };
}

export type ExportState = ReturnType<typeof useExport>;
