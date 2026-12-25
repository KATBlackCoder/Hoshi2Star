import { enter } from "./api";
import type { Session } from "./types";

// Of this tab only, and forgotten with it: the port, so the address of the
// page, changes each time the program starts.
const KEPT = "session";

/** The session of this tab: the one of the ticket in the address, or the one
 * it already had. Null when the page was not opened from the terminal. */
export async function openSession(): Promise<Session | null> {
  const ticket = window.location.hash.slice(1);
  if (ticket) {
    // Before anything else: neither the history nor a copy keeps it.
    window.history.replaceState(null, "", window.location.pathname);
    const session = await enter(ticket);
    keepSession(session);
    return session;
  }
  try {
    return JSON.parse(sessionStorage.getItem(KEPT) ?? "null") as Session | null;
  } catch {
    return null;
  }
}

/** Also where the user is, to find it again when the page is reloaded. */
export function keepSession(session: Session) {
  sessionStorage.setItem(KEPT, JSON.stringify(session));
}
