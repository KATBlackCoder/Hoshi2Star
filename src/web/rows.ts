import type { Line } from "./types";

/** Lines shown at a time. */
export const PAGE = 50;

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
