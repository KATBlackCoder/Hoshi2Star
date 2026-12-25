import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";

/** Another text was written since the typing began (WB-D6): both are shown, and
 * the user chooses. */
export function Changed({
  title,
  text,
  lang,
  isSaving,
  keep,
  drop,
}: {
  title: string;
  /** The one there is now. */
  text: string;
  lang: string;
  isSaving: boolean;
  keep: () => void;
  drop: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div role="alert" className="grid gap-1.5 rounded-lg border p-2">
      <p className="font-medium">{title}</p>
      <p lang={lang} className="text-safe text-base whitespace-pre-wrap">
        {text || t("changedEmpty")}
      </p>
      <div className="flex flex-wrap gap-2">
        <Button size="sm" variant="outline" disabled={isSaving} onClick={keep}>
          {t("keepMine")}
        </Button>
        <Button size="sm" variant="outline" onClick={drop}>
          {t("takeCurrent")}
        </Button>
      </div>
    </div>
  );
}
