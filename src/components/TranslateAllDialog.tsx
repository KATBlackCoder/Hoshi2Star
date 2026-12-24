import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Input } from "@/components/ui/input";
import { useSettings } from "@/stores/settings";

interface TranslateAllDialogProps {
  open: boolean;
  segmentCount: number;
  fileCount: number;
  onStart: (thresholdMins: number, cooldownMins: number) => void;
  onCancel: () => void;
}

/** `text` as a whole number of minutes, or `fallback` below `min` or empty. */
function minutes(text: string, min: number, fallback: number): number {
  const value = parseInt(text, 10);
  return value >= min ? value : fallback;
}

export function TranslateAllDialog({
  open,
  ...content
}: TranslateAllDialogProps) {
  return (
    <AlertDialog open={open}>
      <AlertDialogContent>
        {/* Mounted at each opening: the fields start from the saved pauses. */}
        <TranslateAllForm {...content} />
      </AlertDialogContent>
    </AlertDialog>
  );
}

function TranslateAllForm({
  segmentCount,
  fileCount,
  onStart,
  onCancel,
}: Omit<TranslateAllDialogProps, "open">) {
  const { t } = useTranslation();
  const { restEveryMins, restMins } = useSettings();
  const [threshold, setThreshold] = useState(String(restEveryMins));
  const [cooldown, setCooldown] = useState(String(restMins));

  function handleStart() {
    onStart(
      minutes(threshold, 1, restEveryMins),
      minutes(cooldown, 0, restMins),
    );
  }

  return (
    <>
      <AlertDialogHeader>
        <AlertDialogTitle>
          {t("toolbar.translateAllDialogTitle")}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {t("toolbar.translateAllDialogDesc", {
            count: segmentCount,
            files: fileCount,
          })}
        </AlertDialogDescription>
      </AlertDialogHeader>

      <div className="grid gap-3 py-2">
        <div className="grid grid-cols-2 items-center gap-3">
          <label
            htmlFor="ta-threshold"
            className="text-xs text-muted-foreground"
          >
            {t("toolbar.translateAllThreshold")}
          </label>
          <Input
            id="ta-threshold"
            type="number"
            min={1}
            className="h-7 text-xs"
            value={threshold}
            onChange={(e) => setThreshold(e.target.value)}
          />
        </div>
        <div className="grid grid-cols-2 items-center gap-3">
          <label
            htmlFor="ta-cooldown"
            className="text-xs text-muted-foreground"
          >
            {t("toolbar.translateAllCooldown")}
          </label>
          <Input
            id="ta-cooldown"
            type="number"
            min={0}
            className="h-7 text-xs"
            value={cooldown}
            onChange={(e) => setCooldown(e.target.value)}
          />
        </div>
      </div>

      <AlertDialogFooter>
        <AlertDialogCancel onClick={onCancel}>
          {t("toolbar.translateAllCancel")}
        </AlertDialogCancel>
        <AlertDialogAction onClick={handleStart}>
          {t("toolbar.translateAllStart")}
        </AlertDialogAction>
      </AlertDialogFooter>
    </>
  );
}
