import { useEffect, useMemo, useState } from "react";
import {
  QueryClient,
  QueryClientProvider,
  useQuery,
} from "@tanstack/react-query";
import { I18nextProvider, useTranslation } from "react-i18next";
import { ApiError, createApi, type Api } from "./api";
import { useExplain } from "./format";
import { Header } from "./Header";
import { createI18n } from "./i18n";
import { LinesScreen } from "./LinesScreen";
import { NamesScreen } from "./NamesScreen";
import { ProgressScreen } from "./ProgressScreen";
import { ProjectsScreen } from "./ProjectsScreen";
import { REFRESH } from "./refresh";
import { keepSession } from "./session";
import type { Session, Target } from "./types";
import { useCheck } from "./useCheck";
import { useCorrections } from "./useCorrections";
import { useDrafts } from "./useDrafts";
import { useExport } from "./useExport";
import { useNames } from "./useNames";

function createClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
        refetchOnWindowFocus: false,
        // This computer answers, with or without the internet.
        networkMode: "always",
      },
    },
  });
}

type Opening =
  | { state: "opening" }
  | { state: "open"; session: Session }
  | { state: "refused"; message: string | null };

export function App({ opening }: { opening: Promise<Session | null> }) {
  const [opened, setOpened] = useState<Opening>({ state: "opening" });
  const language =
    opened.state === "open"
      ? opened.session.language
      : navigator.language.startsWith("fr")
        ? "fr"
        : "en";
  const i18n = useMemo(() => createI18n(language), [language]);
  const [client] = useState(createClient);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);
  useEffect(() => {
    let left = false;
    opening.then(
      (session) => {
        if (left) return;
        setOpened(
          session
            ? { state: "open", session }
            : { state: "refused", message: null },
        );
      },
      (error: unknown) => {
        if (left) return;
        const message = error instanceof ApiError ? error.message : null;
        setOpened({ state: "refused", message });
      },
    );
    return () => {
      left = true;
    };
  }, [opening]);

  return (
    <I18nextProvider i18n={i18n}>
      <QueryClientProvider client={client}>
        {opened.state === "open" ? (
          <Workspace session={opened.session} />
        ) : (
          <Notice message={opened.state === "refused" ? opened.message : ""} />
        )}
      </QueryClientProvider>
    </I18nextProvider>
  );
}

/** An empty message while the page opens; null: not opened from the terminal. */
function Notice({ message }: { message: string | null }) {
  const { t } = useTranslation();
  return (
    <main className="flex h-dvh items-center justify-center p-6 text-center">
      <p role="status">
        {message === "" ? t("opening") : (message ?? t("notOpened"))}
      </p>
    </main>
  );
}

function Workspace({ session }: { session: Session }) {
  const { t } = useTranslation();
  const explain = useExplain();
  const api: Api = useMemo(() => createApi(session.key), [session.key]);
  const [place, setPlace] = useState(session.target);
  const drafts = useDrafts();
  const corrections = useCorrections(api, drafts);
  const names = useNames(api, drafts);
  const { projectId, screen, without } = place;
  // Chosen here, before the server says it.
  const [linesPerPage, setLinesPerPage] = useState<number>();
  const check = useCheck(
    api,
    projectId,
    // A name too changes what is right in a line.
    corrections.count + names.count,
  );

  const go = (
    projectId: string | null,
    screen: Target["screen"],
    without?: Target["without"],
  ) => {
    const target = { projectId, screen, without };
    setPlace(target);
    keepSession({ ...session, target });
  };
  const resize = (size: number) => {
    setLinesPerPage(size);
    // Lost if it fails: the page already says that nobody answers.
    api.show(size).catch(() => undefined);
  };

  const projects = useQuery({
    queryKey: ["projects"],
    queryFn: ({ signal }) => api.projects(signal),
    refetchInterval: projectId ? false : REFRESH,
  });
  const status = useQuery({
    queryKey: ["status", projectId],
    queryFn: ({ signal }) => api.status(projectId ?? "", signal),
    enabled: projectId !== null,
    refetchInterval: REFRESH,
  });
  const exporting = useExport(
    api,
    projectId,
    status.data,
    corrections.count,
    drafts,
  );
  const { step } = exporting;
  // Nothing was left to correct in what was just exported.
  const isExported = step?.name === "ended" && "done" in step.ended;
  const toCorrect = isExported ? 0 : check.result?.toCorrect;
  const error = projectId ? status.error : projects.error;

  const unsaved = drafts.count;
  useEffect(() => {
    if (unsaved === 0) return;
    const warn = (event: BeforeUnloadEvent) => event.preventDefault();
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [unsaved]);
  const title = status.data?.title;
  useEffect(() => {
    document.title = title ? `${title} · Hoshi2Star` : "Hoshi2Star";
  }, [title]);

  return (
    <div className="flex h-dvh flex-col">
      <Header
        theme={session.theme}
        projects={projects.data?.projects ?? []}
        projectId={projectId}
        screen={screen}
        status={status.data}
        isExporting={exporting.isRunning}
        toCorrect={toCorrect}
        go={go}
      />
      {error && (
        <p
          role="alert"
          className="border-b border-destructive/40 bg-destructive/10 px-4 py-2 text-sm"
        >
          {explain(error)}
          {unsaved > 0 && ` ${t("stoppedDrafts")}`}
        </p>
      )}
      {!projectId ? (
        <ProjectsScreen projects={projects.data?.projects} go={go} />
      ) : !status.data ? (
        <p className="p-6 text-muted-foreground">{!error && t("loading")}</p>
      ) : screen === "progress" ? (
        <ProgressScreen
          api={api}
          status={status.data}
          exporting={exporting}
          names={session.names}
          left={toCorrect}
          show={(screen) => go(projectId, screen)}
        />
      ) : screen === "names" ? (
        <NamesScreen
          key={projectId}
          api={api}
          status={status.data}
          drafts={drafts}
          names={names}
          entries={session.names}
          size={linesPerPage ?? status.data.linesPerPage}
          resize={resize}
          showLines={(name) => go(projectId, "lines", name)}
        />
      ) : (
        <LinesScreen
          key={`${projectId} ${screen} ${without?.id ?? ""}`}
          api={api}
          status={status.data}
          filter={screen === "lines" ? "all" : screen}
          without={without}
          drafts={drafts}
          corrections={corrections}
          size={linesPerPage ?? status.data.linesPerPage}
          resize={resize}
          check={check}
          exporting={exporting}
          names={session.names}
        />
      )}
    </div>
  );
}
