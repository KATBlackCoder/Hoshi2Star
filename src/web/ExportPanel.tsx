import { useMutation } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { ApiError, type Api } from "./api";
import { useExplain, useNumber } from "./format";
import type { Exported, Session, Status } from "./types";
import type { ExportState } from "./useExport";

interface ExportProps {
  status: Status;
  exporting: ExportState;
  names: Session["names"];
}

export function ExportButton({ status, exporting, names }: ExportProps) {
  return (
    <Button
      className="justify-self-start"
      disabled={status.busy || exporting.isRunning}
      onClick={exporting.ask}
    >
      {names.export}
    </Button>
  );
}

interface ExportPanelProps extends ExportProps {
  api: Api;
  /** To the lines that prevent the export. */
  toCorrect: () => void;
}

/** What the export asks, does, or did. Nothing before the first one. */
export function ExportPanel(props: ExportPanelProps) {
  const { api, status, exporting, names, toCorrect } = props;
  const { t } = useTranslation();
  const { step, unsaved, start, close } = exporting;
  if (!step) return null;
  return (
    <section
      aria-label={names.export}
      className="grid max-h-[50dvh] shrink-0 gap-2 overflow-y-auto border-t bg-card px-4 py-3 text-sm"
    >
      {step.name === "asking" ? (
        <>
          <p role="alert">{t("export.unsaved", { count: unsaved })}</p>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" onClick={close}>
              {t("export.back")}
            </Button>
            <Button variant="outline" onClick={start}>
              {t("export.anyway")}
            </Button>
          </div>
        </>
      ) : step.name === "running" ? (
        <p role="status">{t("export.running")}</p>
      ) : "done" in step.ended ? (
        <Done api={api} status={status} done={step.ended.done} close={close} />
      ) : (
        <Refusal
          error={step.ended.error}
          everything={names.everything}
          toCorrect={() => {
            close();
            toCorrect();
          }}
          close={close}
        />
      )}
    </section>
  );
}

/** The words of the end of the menu. */
function Done({
  api,
  status,
  done,
  close,
}: {
  api: Api;
  status: Status;
  done: Exported;
  close: () => void;
}) {
  const { t } = useTranslation();
  const explain = useExplain();
  const number = useNumber();
  const folder = useMutation({
    mutationFn: () => api.openFolder(status.id),
    networkMode: "always",
  });
  const total = number(status.stats.totalSegments);
  return (
    <>
      <p role="status" className="font-medium">
        {t(done.unchanged ? "export.unchanged" : "export.ready")}
      </p>
      <dl className="grid grid-cols-[auto_1fr] gap-x-4">
        <dt className="text-muted-foreground">{t("export.lines")}</dt>
        <dd>{t("export.linesDone", { total })}</dd>
        <dt className="text-muted-foreground">{t("export.zip")}</dt>
        <dd className="text-safe select-all">{done.zipPath}</dd>
      </dl>
      {done.warnings.length > 0 && (
        <ul className="list-disc rounded-lg border bg-star/15 py-2 pr-3 pl-7">
          {done.warnings.map((warning) => (
            <li key={warning} className="text-safe">
              {warning}
            </li>
          ))}
        </ul>
      )}
      <p>{t("export.play")}</p>
      <div className="flex flex-wrap items-center gap-2">
        <Button
          variant="outline"
          disabled={folder.isPending}
          onClick={() => folder.mutate()}
        >
          {t("export.openFolder")}
        </Button>
        <Button variant="ghost" onClick={close}>
          {t("export.close")}
        </Button>
        <span role="status" className="text-safe">
          {folder.error
            ? explain(folder.error)
            : folder.data &&
              t(folder.data.opened ? "export.folderOpen" : "export.folderNot", {
                folder: folder.data.folder,
              })}
        </span>
      </div>
    </>
  );
}

function Refusal({
  error,
  everything,
  toCorrect,
  close,
}: {
  error: unknown;
  everything: string;
  toCorrect: () => void;
  close: () => void;
}) {
  const { t } = useTranslation();
  const explain = useExplain();
  const code = error instanceof ApiError ? error.code : "";
  const isUntranslated = code === "export_untranslated";
  return (
    <>
      <p role="alert" className="text-safe whitespace-pre-wrap">
        {explain(error)}
      </p>
      {isUntranslated && (
        <p>{t("progress.translate", { action: everything })}</p>
      )}
      <div className="flex flex-wrap gap-2">
        {(isUntranslated || code === "export_critical_qa") && (
          <Button variant="outline" onClick={toCorrect}>
            {t("export.toCorrect")}
          </Button>
        )}
        <Button variant="ghost" onClick={close}>
          {t("export.close")}
        </Button>
      </div>
    </>
  );
}
