import { beforeEach, describe, expect, it, vi } from "vitest";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { toast } from "sonner";
import { mockIPC } from "@tauri-apps/api/mocks";
import { renderWithQuery } from "@/test/renderWithQuery";

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => null),
}));

import { ProjectList } from "@/components/editor/ProjectList";
import i18n from "@/lib/i18n";
import { useProjectStore } from "@/stores/project";
import type { Project, ProjectStats } from "@/lib/types";

const initialState = useProjectStore.getState();

function renderList() {
  return renderWithQuery(<ProjectList />);
}

function makeProject(id: string, name: string): Project {
  return {
    id,
    name,
    engine: "mv_mz",
    gamePath: `/tmp/${id}`,
    createdAt: "2026-07-01 00:00:00",
    updatedAt: "2026-07-01 00:00:00",
  } as Project;
}

const STATS_P2: ProjectStats = {
  fileCount: 1,
  totalSegments: 20,
  untranslatedCount: 3,
  translatedCount: 15,
  needsReviewCount: 1,
  reviewedCount: 1,
  resumableCount: 0,
};

beforeEach(() => {
  useProjectStore.setState(initialState, true);
});

describe("ProjectList — per-project stats resilience (Phase 3)", () => {
  it("still shows p2's stats bar when p1's get_project_stats fails", async () => {
    useProjectStore.setState({
      projects: [makeProject("p1", "Broken"), makeProject("p2", "Healthy")],
    });

    mockIPC((cmd, args) => {
      if (cmd === "list_projects") return [];
      if (cmd === "get_project_stats") {
        const { projectId } = args as { projectId: string };
        if (projectId === "p1") throw new Error("db locked");
        return STATS_P2;
      }
      throw new Error(`unexpected command: ${cmd}`);
    });

    renderList();

    // p2's bar renders despite p1's failure (Promise.allSettled).
    expect(await screen.findByText("✓ 15")).toBeInTheDocument();
    expect(screen.getByText("◎ 1")).toBeInTheDocument();
    expect(screen.getByText("⚠ 1")).toBeInTheDocument();
    // Only ONE stats bar in the list — p1 has none.
    expect(screen.getAllByText(/^✓ /)).toHaveLength(1);
    expect(screen.getByText("Broken")).toBeInTheDocument();
  });
});

describe("ProjectList — deletion", () => {
  it.each([
    ["project_busy: another operation is running", "lockErrors.projectBusy"],
    ["disk I/O error", "projectList.deleteError"],
  ])("explains a refusal (%s)", async (backendError, key) => {
    useProjectStore.setState({ projects: [makeProject("p1", "Held")] });
    mockIPC((cmd) => {
      if (cmd === "delete_project") throw backendError;
      if (cmd === "get_project_stats") return STATS_P2;
      return [];
    });
    const error = vi.spyOn(toast, "error");
    renderList();

    await userEvent.click(
      screen.getByRole("button", { name: "Supprimer le projet — Held" }),
    );
    await userEvent.click(screen.getByRole("button", { name: "Supprimer" }));

    await waitFor(() => expect(error).toHaveBeenCalledWith(i18n.t(key)));
    error.mockRestore();
  });
});
