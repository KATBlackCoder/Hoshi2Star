import { Moon, Sun } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Hoshi2StarMark } from "@/components/brand/Hoshi2StarMark";
import { Button } from "@/components/ui/button";
import { useNumber } from "./format";
import { useTheme } from "./theme";
import type { Project, Screen, Status } from "./types";

interface HeaderProps {
  theme: string;
  projects: Project[];
  projectId: string | null;
  screen: Screen;
  status: Status | undefined;
  isExporting: boolean;
  /** Counted by the last check of the whole game, if there was one. */
  toCorrect: number | undefined;
  go: (projectId: string | null, screen: Screen) => void;
}

/** The game shown, always named; then what happens in the terminal (WB-D14). */
export function Header(props: HeaderProps) {
  const { projects, projectId, screen, status, isExporting, toCorrect, go } =
    props;
  const { t } = useTranslation();
  const number = useNumber();
  const theme = useTheme(props.theme);
  const isProgress = screen === "progress";
  const current = isProgress || screen === "names" ? screen : "lines";
  const waiting = status?.waiting;
  return (
    <header className="border-b bg-card">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2 px-4 py-2">
        <Hoshi2StarMark compact />
        <select
          aria-label={t("game")}
          className="h-10 max-w-full min-w-0 flex-1 truncate rounded-lg border border-input bg-background px-2 font-medium sm:max-w-md"
          value={projectId ?? ""}
          onChange={(event) => go(event.target.value || null, "lines")}
        >
          <option value="">{t("chooseGame")}</option>
          {projects.map((project) => (
            <option key={project.id} value={project.id}>
              {project.title}
            </option>
          ))}
          {/* Opened after the list was read. */}
          {status && !projects.some(({ id }) => id === status.id) && (
            <option value={status.id}>{status.title}</option>
          )}
        </select>
        {projectId && (
          <nav
            aria-label={t("screens.label")}
            className="flex flex-wrap gap-1 max-sm:order-last max-sm:basis-full"
          >
            {(["lines", "names", "progress"] as const).map((name) => {
              const isCurrent = name === current;
              return (
                <Button
                  key={name}
                  variant={isCurrent ? "secondary" : "ghost"}
                  aria-current={isCurrent ? "page" : undefined}
                  onClick={() => !isCurrent && go(projectId, name)}
                >
                  {name === "lines" && toCorrect ? (
                    <span>
                      {t("screens.lines")}{" "}
                      <span className="font-normal">
                        · {t("toCorrectCount", { number: number(toCorrect) })}
                      </span>
                    </span>
                  ) : (
                    t(`screens.${name}`)
                  )}
                </Button>
              );
            })}
          </nav>
        )}
        <Button
          variant="ghost"
          size="icon"
          className="ml-auto size-10"
          aria-label={t(theme.dark ? "theme.light" : "theme.dark")}
          title={t(theme.dark ? "theme.light" : "theme.dark")}
          onClick={theme.toggle}
        >
          {theme.dark ? <Sun /> : <Moon />}
        </Button>
      </div>
      {(status?.busy || isExporting) && !isProgress && (
        <div className="flex flex-wrap items-center gap-x-3 border-t bg-star/15 px-4 py-1 text-sm">
          <span role="status">
            {isExporting
              ? t("export.banner")
              : status?.run
                ? t("runningCount", {
                    done: number(status.run.done),
                    total: number(status.run.total),
                  })
                : t("running")}
          </span>
          <Button variant="link" onClick={() => go(projectId, "progress")}>
            {t("seeProgress")}
          </Button>
        </div>
      )}
      {waiting && waiting.projectId !== projectId && (
        <div className="flex flex-wrap items-center gap-x-3 border-t bg-star/15 px-4 py-1 text-sm">
          <span role="status">
            {t("waitingElsewhere", { title: waiting.title })}
          </span>
          <Button
            variant="link"
            onClick={() => go(waiting.projectId, waiting.screen)}
          >
            {t("goThere")}
          </Button>
        </div>
      )}
    </header>
  );
}
