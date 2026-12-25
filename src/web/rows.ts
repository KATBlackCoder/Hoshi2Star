import type { Line } from "./types";

/** Lines per page: never all of them, the page would become slow (WB-D16). */
export const SIZES = [25, 50, 100, 200];

/** The first line of the page that holds the one at `offset`. */
export const pageStart = (offset: number, size: number) =>
  Math.floor(offset / size) * size;

/** Less than this is the end of the line before. */
const SLIVER = 8;

/** The line of a list the user is looking at: the one last edited if it is in
 * sight, or else the first one that is. */
export function seenLine(box: HTMLElement | null): string | null {
  if (!box) return null;
  const { top, bottom } = box.getBoundingClientRect();
  const head = box.querySelector("thead")?.getBoundingClientRect();
  const isSeen = (row: HTMLElement) => {
    const place = row.getBoundingClientRect();
    return (
      place.top < bottom &&
      place.bottom > Math.max(top, head?.bottom ?? 0) + SLIVER
    );
  };
  const active = box.querySelector<HTMLElement>("[data-line][data-active]");
  if (active && isSeen(active)) return active.dataset.line ?? null;
  const rows = [...box.querySelectorAll<HTMLElement>("[data-line]")];
  return rows.find(isSeen)?.dataset.line ?? null;
}

/** `found`, with the lines of `before` that are being edited, in their place. */
export function merged(
  before: Line[],
  found: Line[],
  isEdited: (id: string) => boolean,
): Line[] {
  const ids = new Set(found.map(({ id }) => id));
  const lines = [...found];
  before.forEach((line, index) => {
    if (!ids.has(line.id) && isEdited(line.id)) lines.splice(index, 0, line);
  });
  return lines;
}
