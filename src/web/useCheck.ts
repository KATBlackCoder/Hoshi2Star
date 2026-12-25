import { useCallback, useEffect, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import type { Api } from "./api";

/** How long after the last correction the whole game is checked. */
const IDLE = 3000;

/**
 * The check of the whole game, the only one that knows whether something is
 * left to correct (WB-D10): when it is asked for, and once after corrections.
 * Never two at a time: what is asked meanwhile is done after.
 *
 * `written`: how many corrections this page made.
 */
export function useCheck(api: Api, projectId: string | null, written: number) {
  const [wanted, setWanted] = useState(0);
  const [begun, setBegun] = useState({
    round: 0,
    written: 0,
    projectId,
  });
  const ask = useCallback(() => setWanted((wanted) => wanted + 1), []);

  const isBegun = begun.round > 0 && begun.projectId === projectId;

  const query = useQuery({
    queryKey: ["check", projectId, begun.round],
    queryFn: ({ signal }) => api.check(projectId ?? "", { limit: 0 }, signal),
    enabled: projectId !== null && isBegun,
    staleTime: Infinity,
    // The last result stays while the next one is made, for the same game.
    placeholderData: (last, from) =>
      from?.queryKey[1] === projectId ? last : undefined,
  });
  if (!query.isFetching && wanted !== begun.round) {
    setBegun({ round: wanted, written, projectId });
  }

  useEffect(() => {
    if (written === 0) return;
    const timer = setTimeout(ask, IDLE);
    return () => clearTimeout(timer);
  }, [written, ask]);

  return {
    ask,
    result: query.data,
    running: query.isFetching,
    error: query.error,
    /** The result knows every correction of this page. */
    upToDate:
      isBegun &&
      !query.isFetching &&
      !query.error &&
      wanted === begun.round &&
      written === begun.written,
  };
}

export type CheckState = ReturnType<typeof useCheck>;
