import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ReactNode } from "react";

// Counts the QA badge of each variant panel: two per comparison card render.
const variantBadgeRenders = vi.hoisted(() => ({ count: 0 }));
vi.mock("@/components/ui/badge", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/components/ui/badge")>();
  return {
    ...actual,
    Badge: (props: Parameters<typeof actual.Badge>[0]) => {
      const text = [props.children].flat().join("");
      if (text.includes(" · ")) variantBadgeRenders.count += 1;
      return <actual.Badge {...props} />;
    },
  };
});

vi.mock("@/components/ui/scroll-area", () => ({
  ScrollArea: ({ children }: { children: ReactNode }) => <div>{children}</div>,
}));

const disk = vi.hoisted(() => ({}) as Record<string, unknown>);
vi.mock("@tauri-apps/plugin-store", () => ({
  load: async () => ({
    reload: async () => {},
    get: async (key: string) => disk[key],
  }),
}));

import { PilotComparisonWorkspace } from "@/components/pilot/PilotComparisonWorkspace";
import type { PilotRunReport, Project } from "@/lib/types";
import { usePilotStore } from "@/stores/pilot";
import { useProjectStore } from "@/stores/project";
import i18n from "@/lib/i18n";

const PROJECT: Project = {
  id: "p1",
  name: "Moon Test",
  engine: "mv_mz",
  gamePath: "/tmp/moon-test",
  sourceLang: "ja",
  targetLang: "fr",
  createdAt: "2026-08-26",
  updatedAt: "2026-08-26",
};

const METRICS = {
  calls: [],
  requestCount: 1,
  inputUnits: 1,
  promptChars: 100,
  promptTokens: 20,
  completionTokens: 10,
  totalTokens: 30,
  durationMs: 500,
  attempts: 1,
};

const REPORT: PilotRunReport = {
  preparation: {
    engine: "mv_mz",
    sourceLanguage: "ja",
    targetLanguage: "fr",
    totalFiles: 1,
    totalSegments: 1,
    sampleSize: 1,
    byKind: { dialogue: 1 },
    byCategory: { dialogue: 1 },
    sample: [],
    isolation: {
      personalDatabaseAccessed: false,
      gameFilesWritten: 0,
      databaseRemoved: true,
    },
  },
  comparisons: [
    {
      segment: {
        stableKey: "Map001.json::/events/1",
        fileName: "Map001.json",
        jsonKey: "/events/1",
        sourceText: "行こう",
        segmentKind: "dialogue",
        sceneId: "event:1",
        speaker: "勇者",
        branchPath: null,
        category: "dialogue",
        hasPlaceholders: false,
        context: {
          segmentKind: "dialogue",
          sceneId: "event:1",
          speaker: "勇者",
          branchPath: null,
          previous: [],
          following: [],
        },
      },
      baseline: {
        translatedText: "Allons-y.",
        qa: { score: 100, errors: [] },
        qualityFlags: [],
        needsReview: false,
        fromTm: false,
      },
      contextual: {
        translatedText: "On y va !",
        qa: { score: 100, errors: [] },
        qualityFlags: [],
        needsReview: false,
        fromTm: false,
      },
      changed: true,
      contextAvailable: true,
    },
  ],
  baseline: { metrics: METRICS, averageQaScore: 100, needsReviewCount: 0 },
  contextual: { metrics: METRICS, averageQaScore: 100, needsReviewCount: 0 },
  changedCount: 1,
};

beforeEach(() => {
  useProjectStore.setState({
    projects: [PROJECT],
    activeProjectId: PROJECT.id,
  });
  usePilotStore.setState({
    isOpen: true,
    isRunning: false,
    sampleSize: 12,
    progress: null,
    report: null,
    error: null,
    categoryFilter: "all",
    decisions: {},
  });
});

describe("PilotComparisonWorkspace", () => {
  it("shows the conservative setup before any provider call", () => {
    render(<PilotComparisonWorkspace />);

    expect(screen.getByText(i18n.t("pilot.title"))).toBeInTheDocument();
    expect(
      screen.getByRole("spinbutton", { name: i18n.t("pilot.sampleSize") }),
    ).toHaveValue(12);
    expect(
      screen.getByRole("button", { name: i18n.t("pilot.start") }),
    ).toBeInTheDocument();
  });

  it("compares with the server written by another program", async () => {
    disk.provider_url = "https://pod.example/v1";
    const { runPilot } = usePilotStore.getState();
    const run = vi.fn(async () => {});
    usePilotStore.setState({ runPilot: run });
    render(<PilotComparisonWorkspace />);
    await userEvent.click(
      screen.getByRole("button", { name: i18n.t("pilot.start") }),
    );
    await waitFor(() =>
      expect(run).toHaveBeenCalledWith(
        PROJECT,
        expect.objectContaining({ url: "https://pod.example/v1" }),
      ),
    );
    usePilotStore.setState({ runPilot });
    delete disk.provider_url;
  });

  it("shows both variants and keeps the human decision local", async () => {
    usePilotStore.setState({ report: REPORT });
    render(<PilotComparisonWorkspace />);

    expect(screen.getByText("Allons-y.")).toBeInTheDocument();
    expect(screen.getByText("On y va !")).toBeInTheDocument();
    expect(screen.getByText("行こう")).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", {
        name: i18n.t("pilot.decision.contextual"),
      }),
    );
    expect(usePilotStore.getState().decisions).toEqual({
      "Map001.json::/events/1": "contextual",
    });
  });

  it("re-renders only the card whose decision changed (audit R8)", async () => {
    const [first] = REPORT.comparisons;
    const comparisons = ["1", "2", "3"].map((n) => ({
      ...first,
      segment: { ...first.segment, stableKey: `Map001.json::/events/${n}` },
    }));
    usePilotStore.setState({ report: { ...REPORT, comparisons } });
    render(<PilotComparisonWorkspace />);
    const before = variantBadgeRenders.count;

    await userEvent.click(
      screen.getAllByRole("button", {
        name: i18n.t("pilot.decision.contextual"),
      })[0],
    );

    expect(usePilotStore.getState().decisions).toEqual({
      "Map001.json::/events/1": "contextual",
    });
    // Two variant badges per card: only the first card renders again.
    expect(variantBadgeRenders.count - before).toBe(2);
  });
});
