import { useTranslation } from "react-i18next";
import { useNumber } from "./format";
import { ExportButton, ExportPanel } from "./ExportPanel";
import type { Api } from "./api";
import type { Session, Status } from "./types";
import type { ExportState } from "./useExport";

export function ProgressScreen({
  api,
  status,
  exporting,
  names,
  toCorrect,
}: {
  api: Api;
  status: Status;
  exporting: ExportState;
  names: Session["names"];
  toCorrect: () => void;
}) {
  const { t } = useTranslation();
  const number = useNumber();
  const { totalSegments: total, untranslatedCount } = status.stats;
  const done = total - untranslatedCount;
  const percent = total > 0 ? Math.floor((done * 100) / total) : 100;
  const next = status.busy
    ? "progress.wait"
    : untranslatedCount > 0
      ? "progress.translate"
      : "progress.finish";
  return (
    <main className="min-h-0 flex-1 overflow-y-auto p-4">
      <div className="mx-auto grid max-w-3xl gap-6">
        <section className="grid gap-2">
          <h1 className="text-lg font-semibold">{t("screens.progress")}</h1>
          <div className="flex items-center gap-3">
            <div
              role="progressbar"
              aria-label={t("screens.progress")}
              aria-valuenow={percent}
              className="h-3 flex-1 overflow-hidden rounded-full bg-muted"
            >
              <div
                className="h-full bg-primary"
                style={{ width: `${percent}%` }}
              />
            </div>
            <span className="tabular-nums">{percent} %</span>
          </div>
          <p>
            {t("progress.done", { done: number(done), total: number(total) })}
          </p>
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
        <section className="grid gap-2">
          <h2 className="font-semibold">{t("progress.next")}</h2>
          {!exporting.isRunning && (
            <p>{t(next, { action: names.everything })}</p>
          )}
          <ExportButton status={status} exporting={exporting} names={names} />
          <ExportPanel
            api={api}
            status={status}
            exporting={exporting}
            names={names}
            toCorrect={toCorrect}
          />
        </section>
      </div>
    </main>
  );
}
