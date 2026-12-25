import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { useNumber } from "./format";
import { ExportButton, ExportPanel } from "./ExportPanel";
import { Gauge } from "./Gauge";
import type { Api } from "./api";
import type { Screen, Session, Status } from "./types";
import type { ExportState } from "./useExport";

export function ProgressScreen({
  api,
  status,
  exporting,
  names,
  left,
  show,
}: {
  api: Api;
  status: Status;
  exporting: ExportState;
  names: Session["names"];
  /** Lines to correct, once the whole game was checked. */
  left: number | undefined;
  show: (screen: Screen) => void;
}) {
  const { t } = useTranslation();
  const number = useNumber();
  const { totalSegments: total, untranslatedCount } = status.stats;
  const { step } = exporting;
  const isExported = step?.name === "ended" && "done" in step.ended;
  // One thing to do, from what is known.
  const next = status.busy
    ? "wait"
    : untranslatedCount > 0
      ? "translate"
      : left
        ? "correct"
        : "finish";
  return (
    <main className="min-h-0 flex-1 overflow-y-auto p-4">
      <div className="mx-auto grid max-w-3xl gap-6">
        <section className="grid gap-3">
          <h1 className="text-lg font-semibold">{t("screens.progress")}</h1>
          <Gauge stats={status.stats} label={t("screens.progress")} />
          <dl className="grid grid-cols-3 gap-2">
            <Figure
              name={t("progress.translated")}
              value={number(total - untranslatedCount)}
              about={t("progress.of", { total: number(total) })}
            />
            <Figure
              name={t("progress.left")}
              value={number(untranslatedCount)}
            />
            {left !== undefined && (
              <Figure
                name={t("progress.toCorrect")}
                value={number(left)}
                about={t(
                  untranslatedCount > 0
                    ? "progress.withUntranslated"
                    : "progress.beforeExport",
                )}
              />
            )}
          </dl>
          <p role="status" className="text-muted-foreground">
            {status.run
              ? t("runningCount", {
                  done: number(status.run.done),
                  total: number(status.run.total),
                })
              : t(
                  exporting.isRunning
                    ? "export.banner"
                    : status.busy
                      ? "running"
                      : "progress.idle",
                )}
          </p>
        </section>
        <section className="grid gap-3">
          <h2 className="font-semibold">{t("progress.next")}</h2>
          {!exporting.isRunning && !isExported && (
            <p>{t(`progress.${next}`, { action: names.everything })}</p>
          )}
          <div className="flex flex-wrap gap-2">
            {next === "wait" && !exporting.isRunning && (
              <Button onClick={() => show("lines")}>
                {t("progress.readLines")}
              </Button>
            )}
            {next === "correct" && (
              <Button onClick={() => show("toCorrect")}>
                {t("export.toCorrect")}
              </Button>
            )}
            {/* Always there: only the export itself knows whether it is refused. */}
            <ExportButton
              status={status}
              exporting={exporting}
              names={names}
              isMain={next === "finish" && !isExported}
            />
          </div>
          <ExportPanel
            api={api}
            status={status}
            exporting={exporting}
            names={names}
            toCorrect={() => show("toCorrect")}
          />
        </section>
      </div>
    </main>
  );
}

function Figure({
  name,
  value,
  about,
}: {
  name: string;
  value: string;
  about?: string;
}) {
  return (
    <div className="rounded-lg border bg-card px-3 py-2">
      <dt className="text-sm text-muted-foreground">{name}</dt>
      <dd className="text-2xl font-semibold tabular-nums">{value}</dd>
      {about && <dd className="text-sm text-muted-foreground">{about}</dd>}
    </div>
  );
}
