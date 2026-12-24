import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useProjectStore } from "@/stores/project";
import { useEditorStore } from "@/stores/editor";
import { ensureModelConfigured, useLlmStore } from "@/stores/llm";
import { useSettingsStore } from "@/stores/settings";
import type {
  ExportPreflight,
  FitScan,
  FontScanResult,
  ProjectStats,
} from "@/lib/types";
import { wolfReadErrorDetail, wolfReadErrorKey } from "@/lib/projectError";
import { errorMessage } from "@/lib/utils";
import { exportApi } from "@/lib/api/export";
import { projectApi } from "@/lib/api/project";
import { textFitApi } from "@/lib/api/textFit";

const INTEGRITY_ERROR_PREFIX = "Export blocked: the integrity check found";

/** Problem lines of an export refused by the integrity check, else `null`. */
export function integrityIssuesOf(error: string): string[] | null {
  if (!error.startsWith(INTEGRITY_ERROR_PREFIX)) return null;
  return error
    .split("\n")
    .slice(1)
    .map((line) => line.trim())
    .filter(Boolean);
}

// ---------------------------------------------------------------------------
// Hook
// ---------------------------------------------------------------------------

export function useAppHandlers() {
  const [showSettings, setShowSettings] = useState(false);
  const [showAbout, setShowAbout] = useState(false);
  const [exportDialog, setExportDialog] = useState<
    null | "confirm" | "blocked"
  >(null);
  const [exportStats, setExportStats] = useState<ProjectStats | null>(null);
  const [showTranslateAll, setShowTranslateAll] = useState(false);
  const [translateAllStats, setTranslateAllStats] =
    useState<ProjectStats | null>(null);
  const [showFontDialog, setShowFontDialog] = useState(false);
  const [fontScanResult, setFontScanResult] = useState<FontScanResult | null>(
    null,
  );
  const [isExporting, setIsExporting] = useState(false);
  const [exportPreflight, setExportPreflight] =
    useState<ExportPreflight | null>(null);
  const [exportFit, setExportFit] = useState<FitScan | null>(null);
  const [switchLocale, setSwitchLocale] = useState(false);
  const [integrityIssues, setIntegrityIssues] = useState<string[] | null>(null);
  const [showDebugExport, setShowDebugExport] = useState(false);

  const { t } = useTranslation();
  const activeProjectId = useProjectStore((s) => s.activeProjectId);
  const activeFileId = useEditorStore((s) => s.activeFileId);
  // Actions only: subscribing to the whole LLM store would re-render App on
  // every progress / cooldown event of a run.
  const startTranslation = useLlmStore((s) => s.startTranslation);
  const startTranslateAll = useLlmStore((s) => s.startTranslateAll);
  const saveRestPauses = useSettingsStore((s) => s.saveRestPauses);

  async function handleExportAll() {
    if (!activeProjectId) return;
    try {
      const stats = await projectApi.stats(activeProjectId);
      setExportStats(stats);
      if (stats.untranslatedCount > 0) {
        setExportDialog("blocked");
        return;
      }
      // Optional switches are offered per export and always start off.
      setSwitchLocale(false);
      setExportPreflight(await loadPreflight(activeProjectId));
      setExportFit(await loadFitSummary(activeProjectId));
      setExportDialog("confirm");
    } catch (err) {
      toast.error(t("toasts.exportError", { error: errorMessage(err) }));
    }
  }

  async function loadPreflight(
    projectId: string,
  ): Promise<ExportPreflight | null> {
    try {
      return await exportApi.preflight(projectId);
    } catch {
      // Non-fatal: the optional switches are simply not offered.
      return null;
    }
  }

  /** What text fitting will do at export (only when it is enabled). */
  async function loadFitSummary(projectId: string): Promise<FitScan | null> {
    try {
      const view = await textFitApi.get(projectId);
      const { enabledDialogue, enabledDescriptions } = view.settings;
      if (!view.supported || !(enabledDialogue || enabledDescriptions))
        return null;
      return await textFitApi.scan({ projectId, settings: null });
    } catch {
      return null;
    }
  }

  async function handleExportConfirm() {
    setExportDialog(null);
    if (!activeProjectId) return;
    try {
      const scan = await exportApi.scanFontStatus(activeProjectId);
      if (scan.engine === "wolf" || scan.engine === "mv_mz") {
        setFontScanResult(scan);
        setShowFontDialog(true);
        return;
      }
    } catch {
      // scan failure is non-fatal — export without font dialog
    }
    await doExport(null, false);
  }

  async function doExport(fontSize: number | null, replaceExisting: boolean) {
    if (!activeProjectId) return;
    setIsExporting(true);
    try {
      const zipPath = await exportApi.exportProject({
        projectId: activeProjectId,
        fontSize,
        replaceExisting,
        setLocale: exportPreflight?.locale ? switchLocale : null,
      });
      toast.success(t("toasts.exportSuccess"), { description: zipPath });
    } catch (err) {
      reportExportError(err);
    } finally {
      setIsExporting(false);
    }
  }

  function reportExportError(err: unknown) {
    const issues = integrityIssuesOf(String(err));
    if (issues) {
      setIntegrityIssues(issues);
    } else if (wolfReadErrorKey(err)) {
      toast.error(t(`toasts.${wolfReadErrorKey(err)}`), {
        description: wolfReadErrorDetail(err),
      });
    } else {
      toast.error(t("toasts.exportError", { error: errorMessage(err) }));
    }
  }

  /** Developer tool: export the translations ready so far, for a test in game. */
  async function handleDebugExportConfirm() {
    setShowDebugExport(false);
    if (!activeProjectId) return;
    setIsExporting(true);
    try {
      const result = await exportApi.exportDebug(activeProjectId);
      toast.success(t("debugExport.success"), {
        description: t("debugExport.successDesc", {
          path: result.zipPath,
          exported: result.exported,
          untranslated: result.untranslated,
          skipped: result.skippedCritical,
        }),
      });
    } catch (err) {
      reportExportError(err);
    } finally {
      setIsExporting(false);
    }
  }

  function handleExportFontApply(fontSize: number, replaceExisting: boolean) {
    setShowFontDialog(false);
    setFontScanResult(null);
    void doExport(fontSize, replaceExisting);
  }

  async function handleExportFontSkip() {
    setShowFontDialog(false);
    const scan = fontScanResult;
    setFontScanResult(null);
    setIsExporting(true);
    try {
      // Strip any prefix already in the DB (written by a previous export before the fix).
      if (activeProjectId && scan && scan.existingFontCount > 0) {
        await exportApi.stripFontPrefixes(activeProjectId);
      }
      await doExport(null, false);
    } catch (err) {
      // Only the prefix removal lands here: nothing was exported.
      reportExportError(err);
    } finally {
      setIsExporting(false);
    }
  }

  async function handleTranslateAll() {
    if (!activeProjectId) return;
    if (!ensureModelConfigured("warning")) {
      setShowSettings(true);
      return;
    }
    try {
      const stats = await projectApi.stats(activeProjectId);
      setTranslateAllStats(stats);
      setShowTranslateAll(true);
    } catch (err) {
      toast.error(t("toasts.translateAllError", { error: errorMessage(err) }));
    }
  }

  function handleTranslateAllStart(
    thresholdMins: number,
    cooldownMins: number,
  ) {
    setShowTranslateAll(false);
    if (!activeProjectId) return;
    saveRestPauses(thresholdMins, cooldownMins).catch((err: unknown) => {
      // Not worth stopping the run: the pauses are asked again next time.
      console.warn("[h2s] pauses not saved:", err);
    });
    void startTranslateAll(activeProjectId, thresholdMins, cooldownMins);
  }

  function handleTranslate() {
    if (!ensureModelConfigured("warning")) {
      setShowSettings(true);
      return;
    }
    void startTranslation([], activeFileId ?? undefined);
  }

  return {
    // State
    showSettings,
    showAbout,
    exportDialog,
    exportStats,
    showTranslateAll,
    translateAllStats,
    showFontDialog,
    fontScanResult,
    isExporting,
    exportPreflight,
    exportFit,
    switchLocale,
    integrityIssues,
    showDebugExport,
    // Setters
    setShowSettings,
    setShowAbout,
    setExportDialog,
    setShowTranslateAll,
    setSwitchLocale,
    setIntegrityIssues,
    setShowDebugExport,
    // Handlers
    handleExportAll,
    handleExportConfirm,
    handleExportFontApply,
    handleExportFontSkip,
    handleDebugExportConfirm,
    handleTranslateAll,
    handleTranslateAllStart,
    handleTranslate,
  };
}
