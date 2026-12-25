import type { ReactNode, Ref } from "react";
import {
  Table,
  TableBody,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { cn } from "@/lib/utils";

/**
 * A table that scrolls alone, its titles always in sight. In a narrow window,
 * each row becomes a small block, so that nothing has to be scrolled sideways:
 * the roles are written, because a browser forgets them with the layout.
 */
export function PageTable({
  label,
  columns,
  isBusy,
  box,
  onScroll,
  message,
  children,
}: {
  label: string;
  /** Their titles, and the width of each one: the others share what is left. */
  columns: { name: string; width?: string }[];
  isBusy: boolean;
  box: Ref<HTMLDivElement>;
  onScroll?: () => void;
  /** Instead of rows. */
  message?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div
      ref={box}
      onScroll={onScroll}
      className="min-h-0 flex-1 scroll-pt-10 overflow-y-auto"
      aria-busy={isBusy}
    >
      <Table
        role="table"
        aria-label={label}
        className="block md:table md:table-fixed"
      >
        <TableHeader
          role="rowgroup"
          className="max-md:sr-only md:bg-muted md:backdrop-blur-none"
        >
          <tr role="row">
            {columns.map(({ name, width }) => (
              <TableHead
                key={name}
                role="columnheader"
                scope="col"
                className={width}
              >
                {name}
              </TableHead>
            ))}
          </tr>
        </TableHeader>
        <TableBody role="rowgroup" className="block md:table-row-group">
          {children}
        </TableBody>
      </Table>
      {message}
    </div>
  );
}

/** Where the user is: a line on its left, under the details too. */
export const CURRENT_ROW =
  "bg-accent/40 shadow-[inset_3px_0_0_var(--primary)] hover:bg-accent/40";

/** What there is to say about the row above, over the whole width. */
export function DetailRow({
  columns,
  indent = "md:pl-57",
  className,
  children,
}: {
  columns: number;
  /** Under which column. */
  indent?: string;
  className?: string;
  children: ReactNode;
}) {
  return (
    <TableRow role="row" className={`block md:table-row ${className ?? ""}`}>
      <td
        role="cell"
        colSpan={columns}
        className={cn("block px-3 pb-2 md:table-cell", indent)}
      >
        <div className="grid gap-2">{children}</div>
      </td>
    </TableRow>
  );
}
