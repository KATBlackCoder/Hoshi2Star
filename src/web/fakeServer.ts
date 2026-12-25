import { vi } from "vitest";
import type {
  Exported,
  Line,
  Name,
  Names,
  Session,
  Status,
  Verdict,
} from "./types";

/** A server for the tests of the page: a few lines, and the rules it needs. */
export function fakeServer(
  texts: [source: string, target: string][],
  /** The number of the file of a line. */
  file: (index: number) => number = () => 1,
) {
  const lines: Line[] = texts.map(([source, target], index) => ({
    id: `s${index + 1}`,
    number: index + 1,
    file: `Map${file(index)}.json`,
    speaker: null,
    source,
    target,
    status: target ? "translated" : "untranslated",
  }));
  const server = {
    lines,
    names: [] as Name[],
    contradictions: [] as Names["contradictions"],
    scanned: true,
    calls: [] as { method: string; path: string; body: unknown }[],
    stopped: false,
    /** The lines wait for the model. */
    pending: false,
    previous: new Map<string, string>(),
    exported: {
      zipPath: "/jeux/un/hoshi2star.zip",
      unchanged: false,
      warnings: [],
    } as Exported,
    /** The export lasts until it is called. */
    endExport: null as (() => void) | null,
    isExportLong: false,
    isCheckBroken: false,
    session: {
      key: "key",
      language: "fr",
      theme: "dark",
      names: {
        everything: "« Tout faire »",
        correct: "",
        pointedOut: "",
        export: "Exporter le jeu",
        names: "« Relire les noms »",
        scan: "« Chercher les noms »",
      },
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
      export: null,
      waiting: null,
      position: null,
      linesPerPage: 50,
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
  const refuse = (status: number, code: string, target?: string | null) =>
    Response.json(
      { error: { code, message: code, details: { target } } },
      { status },
    );

  /** The names: the program counts the lines, and says what is in the way. */
  function answerNames(
    method: string,
    id: string | undefined,
    asked: URLSearchParams,
    body: Record<string, string>,
  ) {
    const { names } = server;
    if (method === "GET") {
      const text = asked.get("search") ?? "";
      const found = names.filter((name) =>
        (name.source + name.target).includes(text),
      );
      const offset = Number(asked.get("offset") ?? 0);
      const isShown = offset === 0 && !text;
      return Response.json({
        total: found.length,
        untranslated: names.filter(({ target }) => !target).length,
        scanned: server.scanned,
        offset,
        terms: found.slice(offset, offset + Number(asked.get("limit") ?? 200)),
        contradictions: isShown ? server.contradictions : [],
        contradictory: server.contradictions.length,
        linesToRedo: names.reduce(
          (sum, name) => sum + (name.linesToRedo ?? 0),
          0,
        ),
      } satisfies Names);
    }
    if (server.status.busy) return refuse(409, "project_busy");
    const known = names.find((name) =>
      id ? name.id === id : name.source === body.source,
    );
    if (method === "POST") {
      if (known) {
        const error = { code: "term_known", message: "Ce nom est déjà là." };
        const details = { source: known.source };
        return Response.json({ error: { ...error, details } }, { status: 409 });
      }
      const { source, target } = body;
      const term = {
        id: `n-${source}`,
        source,
        target,
        lines: 1,
        examples: [],
      };
      names.push(term);
      return Response.json({ term });
    }
    if (!known) return refuse(404, "unknown_term");
    if (body.expected !== known.target) {
      return refuse(409, "term_changed", known.target);
    }
    if (method === "DELETE") {
      server.names = names.filter((name) => name !== known);
      return Response.json({});
    }
    known.target = body.target;
    known.linesToRedo = known.lines;
    server.contradictions = [];
    return Response.json({ term: known });
  }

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
    const [, , , list, id] = path.split("/");
    if (list === "terms") {
      return answerNames(method, id && decodeURIComponent(id), asked, body);
    }
    if (path.endsWith("/position")) return Response.json({});
    if (path === "/lines-per-page") return Response.json({});
    if (path.endsWith("/files")) {
      const names = [...new Set(lines.map((line) => line.file))];
      const files = names.map((name) => ({
        id: name,
        name,
        lines: lines.filter((line) => line.file === name).length,
      }));
      return Response.json({ files });
    }
    if (path.endsWith("/context")) {
      return Response.json({ previous: [], following: [] });
    }
    if (path.endsWith("/export/folder")) {
      return Response.json({ opened: false, folder: "/jeux/un" });
    }
    if (path.endsWith("/export")) {
      if (server.status.export?.running) return refuse(409, "export_running");
      const end = () => {
        const isRefused = lines.some(({ target }) => !target);
        const code = "export_untranslated";
        const answer = isRefused
          ? { error: { code, message: "2 lignes ne sont pas traduites." } }
          : server.exported;
        server.status.export = { running: false, answer };
        return Response.json(answer, { status: isRefused ? 409 : 200 });
      };
      if (!server.isExportLong) return end();
      server.status.export = { running: true, answer: null };
      return new Promise<Response>((resolve) => {
        server.endExport = () => resolve(end());
      });
    }
    const ids = asked.get("ids")?.split(",");
    const byId = ids?.flatMap((id) => lines.filter((line) => line.id === id));
    const limit = Number(asked.get("limit") ?? 200);
    if (Number(asked.get("offset")) < 0) return refuse(400, "invalid_input");
    /** Where the page of a list in the order of the game starts. */
    const offsetIn = (list: Line[]) => {
      const place = asked.get("place");
      const at = lines.findIndex(({ id }) => id === asked.get("line")) + 1;
      const before = list.filter(({ number }) =>
        place === "after" ? number <= at : number < at,
      ).length;
      if (!place) return Number(asked.get("offset") ?? 0);
      if (place === "before") return Math.max(0, before - limit);
      return place === "around" ? before - (before % limit) : before;
    };
    const isAsked = ({ source, target, file }: Line) =>
      (source + target).includes(asked.get("search") ?? "") &&
      file === (asked.get("file") ?? file);
    if (path.endsWith("/check")) {
      if (server.isCheckBroken) return refuse(500, "broken");
      const bad = lines.map(judged).filter((l) => l.verdict.kind !== "ok");
      const listed =
        asked.get("filter") === "pointedOut" ? [] : bad.filter(isAsked);
      const offset = offsetIn(listed);
      return Response.json({
        number: server.sent("PUT").length + server.sent("POST").length + 1,
        toCorrect: bad.length,
        pointedOut: 0,
        total: listed.length,
        offset,
        lines: byId?.map(judged) ?? listed.slice(offset, offset + limit),
      });
    }
    if (path.endsWith("/segments")) {
      const found = lines.filter(
        (line) =>
          isAsked(line) &&
          !(asked.has("untranslated") && line.target) &&
          // The lines without a name, for one whose entry is `n-<name>`.
          (!asked.has("term") ||
            line.source.includes(asked.get("term")!.slice(2))),
      );
      const offset = offsetIn(found);
      return Response.json({
        total: found.length,
        offset,
        lines: byId ?? found.slice(offset, offset + limit),
      });
    }
    const line = lines.find(({ id }) => path.split("/")[4] === id);
    if (!line) return refuse(404, "unknown_segment");
    if (method === "POST") {
      line.target = server.previous.get(line.id) ?? "";
      return Response.json({ line: judged(line) });
    }
    if (server.status.export?.running) return refuse(409, "export_running");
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
