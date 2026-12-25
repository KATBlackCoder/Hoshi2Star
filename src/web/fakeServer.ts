import { vi } from "vitest";
import type { Line, Session, Status, Verdict } from "./types";

/** A server for the tests of the page: a few lines, and the rules it needs. */
export function fakeServer(texts: [source: string, target: string][]) {
  const lines: Line[] = texts.map(([source, target], index) => ({
    id: `s${index + 1}`,
    file: "Map001.json",
    speaker: null,
    source,
    target,
    status: target ? "translated" : "untranslated",
  }));
  const server = {
    lines,
    calls: [] as { method: string; path: string; body: unknown }[],
    stopped: false,
    /** The lines wait for the model. */
    pending: false,
    previous: new Map<string, string>(),
    session: {
      key: "key",
      language: "fr",
      theme: "dark",
      names: { everything: "« Tout faire »", correct: "", pointedOut: "" },
      target: { projectId: "p1", screen: "lines" },
    } as Session,
    status: {
      id: "p1",
      title: "Jeu 1",
      engine: "mv_mz",
      sourceLang: "ja",
      targetLang: "fr",
      busy: false,
      run: null,
      waiting: null,
      position: null,
    } as Omit<Status, "stats">,
    sent: (method: string) =>
      server.calls.filter((call) => call.method === method),
  };
  const stats = () => ({
    totalSegments: lines.length,
    untranslatedCount: lines.filter(({ target }) => !target).length,
  });
  const verdict = ({ source, target }: Line): Verdict =>
    !target
      ? { kind: "toCorrect", reasons: ["Pas encore traduite."] }
      : source.includes("\\V[1]") && !target.includes("\\V[1]")
        ? { kind: "toCorrect", reasons: ["Il manque le code du jeu \\V[1]."] }
        : { kind: "ok", reasons: [] };
  const judged = (line: Line) => ({ ...line, verdict: verdict(line) });
  const refuse = (status: number, code: string, target?: string) =>
    Response.json(
      { error: { code, message: code, details: { target } } },
      { status },
    );

  function answer(method: string, url: URL, body: Record<string, string>) {
    const path = url.pathname.replace("/api", "");
    const asked = url.searchParams;
    if (path === "/projects") {
      const { id, title, busy } = server.status;
      const other = { id: "p2", title: "Jeu 2", busy: false };
      return Response.json({
        projects: [{ id, title, busy }, other].map((project) => ({
          ...project,
          missing: false,
          stats: stats(),
        })),
      });
    }
    if (path.endsWith("/status")) {
      return Response.json({ ...server.status, stats: stats() });
    }
    if (path.endsWith("/position")) return Response.json({});
    if (path.endsWith("/context")) {
      return Response.json({ previous: [], following: [] });
    }
    const ids = asked.get("ids")?.split(",");
    const byId = ids?.flatMap((id) => lines.filter((line) => line.id === id));
    if (path.endsWith("/check")) {
      const bad = lines.map(judged).filter((l) => l.verdict.kind !== "ok");
      return Response.json({
        number: server.sent("PUT").length + server.sent("POST").length + 1,
        toCorrect: bad.length,
        pointedOut: 0,
        total: bad.length,
        offset: 0,
        lines: byId?.map(judged) ?? (asked.get("limit") === "0" ? [] : bad),
      });
    }
    if (path.endsWith("/segments")) {
      const search = asked.get("search") ?? "";
      const found = lines.filter(
        ({ source, target }) =>
          (source + target).includes(search) &&
          !(asked.has("untranslated") && target),
      );
      const offset = Number(asked.get("offset") ?? 0);
      return Response.json({
        total: found.length,
        offset,
        lines: byId ?? found.slice(offset, offset + 50),
      });
    }
    const line = lines.find(({ id }) => path.split("/")[4] === id);
    if (!line) return refuse(404, "unknown_segment");
    if (method === "POST") {
      line.target = server.previous.get(line.id) ?? "";
      return Response.json({ line: judged(line) });
    }
    if (server.pending) return refuse(409, "segment_pending_in_run");
    if (body.expected !== line.target) {
      return refuse(409, "segment_changed", line.target);
    }
    server.previous.set(line.id, line.target);
    line.target = body.target;
    return Response.json({ line: judged(line) });
  }

  vi.stubGlobal("fetch", async (path: string, init: RequestInit = {}) => {
    if (server.stopped) throw new TypeError("Failed to fetch");
    const method = init.method ?? "GET";
    const body = JSON.parse((init.body as string | undefined) ?? "{}");
    server.calls.push({ method, path, body });
    return answer(method, new URL(path, "http://127.0.0.1"), body);
  });
  return server;
}
