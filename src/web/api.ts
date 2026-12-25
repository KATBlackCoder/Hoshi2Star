import type {
  Around,
  Check,
  Details,
  Exported,
  GameFile,
  Line,
  Lines,
  Name,
  Names,
  Project,
  Refused,
  Session,
  Status,
} from "./types";

/** A refusal of the server, already explained in the language of the page. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
    readonly details?: Details,
  ) {
    super(message);
  }
}

/** The refusal of an answer. */
export function refusal(status: number, answer: Partial<Refused>): ApiError {
  const { code = "", message = "", details } = answer.error ?? {};
  return new ApiError(status, code, message, details);
}

/** Nobody answers: the program was stopped. */
export class StoppedError extends Error {}

async function call<T>(
  method: string,
  path: string,
  key: string | null,
  body?: unknown,
  signal?: AbortSignal,
): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}`, {
      method,
      signal,
      headers: {
        ...(key ? { Authorization: `Bearer ${key}` } : {}),
        ...(body === undefined ? {} : { "Content-Type": "application/json" }),
      },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch (error) {
    if (signal?.aborted) throw error;
    throw new StoppedError();
  }
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw refusal(response.status, answer);
  }
  return answer as T;
}

export function enter(ticket: string): Promise<Session> {
  return call("POST", "/session", null, { ticket });
}

type Query = Record<string, string | number | boolean | undefined>;

function query(values: Query): string {
  const found = Object.entries(values).flatMap(([name, value]) =>
    value === undefined || value === "" ? [] : [[name, String(value)]],
  );
  return found.length ? `?${new URLSearchParams(found)}` : "";
}

/** The routes, with the key of the session. */
export function createApi(key: string) {
  const get = <T>(path: string, signal?: AbortSignal) =>
    call<T>("GET", path, key, undefined, signal);
  const of = (project: string) => `/projects/${encodeURIComponent(project)}`;
  const line = (project: string, id: string) =>
    `${of(project)}/segments/${encodeURIComponent(id)}`;
  const name = (project: string, id: string) =>
    `${of(project)}/terms/${encodeURIComponent(id)}`;
  return {
    projects: (signal?: AbortSignal) =>
      get<{ projects: Project[] }>("/projects", signal),
    status: (project: string, signal?: AbortSignal) =>
      get<Status>(`${of(project)}/status`, signal),
    files: (project: string, signal?: AbortSignal) =>
      get<{ files: GameFile[] }>(`${of(project)}/files`, signal),
    lines: (project: string, asked: Query, signal?: AbortSignal) =>
      get<Lines>(`${of(project)}/segments${query(asked)}`, signal),
    check: (project: string, asked: Query, signal?: AbortSignal) =>
      get<Check>(`${of(project)}/check${query(asked)}`, signal),
    around: (project: string, id: string, signal?: AbortSignal) =>
      get<Around>(`${line(project, id)}/context`, signal),
    /** Refused if the line no longer holds `expected`. */
    correct: (project: string, id: string, target: string, expected: string) =>
      call<{ line: Line }>("PUT", line(project, id), key, { target, expected }),
    undo: (project: string, id: string) =>
      call<{ line: Line }>("POST", `${line(project, id)}/undo`, key),
    names: (project: string, asked: Query, signal?: AbortSignal) =>
      get<Names>(`${of(project)}/terms${query(asked)}`, signal),
    /** Refused if it is there with a translation. */
    addName: (project: string, source: string, target: string) =>
      call<{ term: Name }>("POST", `${of(project)}/terms`, key, {
        source,
        target,
      }),
    /** For this game only. Refused if it no longer holds `expected`. */
    correctName: (
      project: string,
      id: string,
      target: string,
      expected: string | null,
    ) =>
      call<{ term: Name }>("PUT", name(project, id), key, { target, expected }),
    /** For every game. Refused like a correction. */
    removeName: (project: string, id: string, expected: string | null) =>
      call("DELETE", name(project, id), key, { expected }),
    read: (project: string, segmentId: string) =>
      call("PUT", `${of(project)}/position`, key, { segmentId }),
    /** Answered at its end, which it reaches without this page too. */
    export: (project: string) =>
      call<Exported>("POST", `${of(project)}/export`, key),
    openFolder: (project: string) =>
      call<{ opened: boolean; folder: string }>(
        "POST",
        `${of(project)}/export/folder`,
        key,
      ),
    show: (linesPerPage: number) =>
      call("PUT", "/lines-per-page", key, { linesPerPage }),
  };
}

export type Api = ReturnType<typeof createApi>;
