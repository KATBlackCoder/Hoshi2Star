import type { Stats } from "./types";

/** Never 100 before the last line. */
function percentOf({ totalSegments, untranslatedCount }: Stats) {
  const done = totalSegments - untranslatedCount;
  return totalSegments > 0 ? Math.floor((done * 100) / totalSegments) : 100;
}

/** How much of a game is translated. */
export function Gauge({
  stats,
  label,
}: {
  stats: Stats;
  /** Without one, only drawn: the text around says it. */
  label?: string;
}) {
  const percent = percentOf(stats);
  const role = label
    ? { role: "progressbar", "aria-label": label, "aria-valuenow": percent }
    : { "aria-hidden": true };
  return (
    <span className="flex items-center gap-3">
      <span
        {...role}
        className="h-2 flex-1 overflow-hidden rounded-full bg-muted-foreground/25"
      >
        <span
          className="block h-full bg-primary"
          style={{ width: `${percent}%` }}
        />
      </span>
      <span className="font-medium tabular-nums">{percent} %</span>
    </span>
  );
}
