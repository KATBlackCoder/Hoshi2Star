import { afterEach, describe, expect, it } from "vitest";
import i18n from "@/lib/i18n";
import { errorMessage } from "@/lib/utils";
import en from "@/locales/en.json";
import fr from "@/locales/fr.json";

afterEach(async () => {
  await i18n.changeLanguage("fr");
});

describe("errorMessage", () => {
  it("keeps the message of any other error", () => {
    expect(errorMessage(new Error("db locked"))).toBe("db locked");
    expect(errorMessage("db locked")).toBe("db locked");
  });

  it.each([
    ["project_busy: another operation is running", "projectBusy"],
    // The terminology commands put their own prefix first.
    ["terminology: project_busy: another operation", "projectBusy"],
    ["segment_pending_in_run: still waiting", "segmentPendingInRun"],
    ["export_running: nothing was written", "exportRunning"],
  ] as const)("explains %s in the interface language", async (raw, key) => {
    expect(errorMessage(raw)).toBe(fr.lockErrors[key]);
    expect(errorMessage(new Error(raw))).toBe(fr.lockErrors[key]);
    await i18n.changeLanguage("en");
    expect(errorMessage(raw)).toBe(en.lockErrors[key]);
  });
});
