import { useTranslation } from "react-i18next";
import { useNumber } from "./format";
import { Gauge } from "./Gauge";
import type { Project, Screen } from "./types";

export function ProjectsScreen({
  projects,
  go,
}: {
  projects: Project[] | undefined;
  go: (projectId: string, screen: Screen) => void;
}) {
  const { t } = useTranslation();
  const number = useNumber();
  return (
    <main className="min-h-0 flex-1 overflow-y-auto p-4">
      <div className="mx-auto max-w-3xl">
        <h1 className="mb-3 text-lg font-semibold">{t("chooseGame")}</h1>
        {!projects && <p>{t("loading")}</p>}
        {projects?.length === 0 && <p>{t("noGame")}</p>}
        <ul className="grid gap-2">
          {projects?.map((project) => {
            const { totalSegments, untranslatedCount } = project.stats;
            return (
              <li key={project.id}>
                <button
                  type="button"
                  className="w-full rounded-lg border bg-card p-3 text-left hover:bg-accent"
                  onClick={() =>
                    go(project.id, project.busy ? "progress" : "lines")
                  }
                >
                  <span className="text-safe block font-medium">
                    {project.title}
                    {project.missing && ` (${t("gameMissing")})`}
                  </span>
                  <Gauge stats={project.stats} />
                  <span className="text-sm text-muted-foreground">
                    {t("gameLines", {
                      done: number(totalSegments - untranslatedCount),
                      total: number(totalSegments),
                    })}
                    {project.busy && ` · ${t("running")}`}
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      </div>
    </main>
  );
}
