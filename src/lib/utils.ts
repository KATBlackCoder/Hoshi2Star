import { clsx, type ClassValue } from "clsx"
import i18n from "i18next"
import { twMerge } from "tailwind-merge"

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

/**
 * Markers of a refusal because another operation holds the project, in this
 * app or in the command-line tool (`LockError` in `core/project_lock.rs`,
 * `SEGMENT_PENDING_IN_RUN` and `EXPORT_RUNNING` in `core/segments.rs`).
 */
const LOCK_ERRORS = [
  ["project_busy", "lockErrors.projectBusy"],
  ["segment_pending_in_run", "lockErrors.segmentPendingInRun"],
  ["export_running", "lockErrors.exportRunning"],
] as const

/** What to tell the user when `error` is such a refusal, else `null`. */
export function lockErrorMessage(error: unknown): string | null {
  const text = String(error)
  const found = LOCK_ERRORS.find(([marker]) => text.includes(`${marker}:`))
  return found ? i18n.t(found[1]) : null
}

/**
 * Message of a thrown value: an `Error`'s message, or the value as text. A
 * project held by another operation is explained in the interface language.
 */
export function errorMessage(error: unknown): string {
  const lock = lockErrorMessage(error)
  if (lock) return lock
  return error instanceof Error ? error.message : String(error)
}
