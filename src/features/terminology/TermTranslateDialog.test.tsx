import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { TermTranslateDialog } from "./TermTranslateDialog";
import { terminologyApi } from "./api";
import { toast } from "sonner";
import i18n from "@/lib/i18n";
import fr from "@/locales/fr.json";
import type { ProviderConfig, TerminologyEntry } from "@/lib/types";

const disk = vi.hoisted(() => ({}) as Record<string, unknown>);
vi.mock("@tauri-apps/plugin-store", () => ({
  load: async () => ({
    reload: async () => {},
    get: async (key: string) => disk[key],
  }),
}));

const provider: ProviderConfig = {
  providerId: "ollama",
  url: "http://localhost:11434/v1",
  model: "qwen-test",
  batchSize: 20,
  resourceProfile: "balanced",
};
const entries: TerminologyEntry[] = [
  {
    id: "new",
    sourceLanguage: "ja",
    canonicalText: "勇者",
    normalizedText: "勇者",
    reading: null,
    partOfSpeech: "noun",
    semanticType: "character",
    senseKey: "",
    status: "active",
    origin: "engine",
    confidence: 1,
    occurrenceCount: 2,
    translation: null,
    hasProjectTranslation: false,
    hasGlobalTranslation: false,
    contexts: [],
  },
  {
    id: "done",
    sourceLanguage: "ja",
    canonicalText: "剣",
    normalizedText: "剣",
    reading: null,
    partOfSpeech: "noun",
    semanticType: "item",
    senseKey: "",
    status: "active",
    origin: "engine",
    confidence: 1,
    occurrenceCount: 1,
    translation: {
      id: "translation",
      targetLanguage: "en",
      projectId: null,
      targetText: "Sword",
      enforcement: "preferred",
      confidence: 1,
      providerId: null,
      model: null,
      acceptedVariants: [],
    },
    hasProjectTranslation: false,
    hasGlobalTranslation: true,
    contexts: [],
  },
];

it("estimates tokens and sends only untranslated terms for immediate use", async () => {
  let doneHandler:
    | ((payload: {
        jobId: string;
        summary: { translated: number; scopesWritten: number } | null;
        error: string | null;
      }) => void)
    | undefined;
  vi.spyOn(terminologyApi, "onTranslateProgress").mockResolvedValue(() => {});
  vi.spyOn(terminologyApi, "onTranslateDone").mockImplementation(
    async (handler) => {
      doneHandler = handler;
      return () => {};
    },
  );
  const translate = vi
    .spyOn(terminologyApi, "translate")
    .mockResolvedValue({ jobId: "job" });
  const onDone = vi.fn();
  render(
    <TermTranslateDialog
      open
      entries={entries}
      selectedIds={[]}
      targetLanguage="en"
      projectId="p1"
      providerConfig={provider}
      onOpenChange={vi.fn()}
      onDone={onDone}
    />,
  );
  expect(screen.getByText(/≈ \d+ tokens/)).toBeInTheDocument();
  expect(screen.getByText("qwen-test")).toBeInTheDocument();
  await userEvent.click(
    screen.getByRole("button", { name: "Traduire" }),
  );
  await waitFor(() =>
    expect(translate).toHaveBeenCalledWith(
      expect.objectContaining({
        entryIds: ["new"],
        targetLanguage: "en",
        scope: "project",
      }),
    ),
  );
  doneHandler?.({
    jobId: "job",
    summary: { translated: 1, scopesWritten: 1 },
    error: null,
  });
  expect(onDone).toHaveBeenCalledOnce();
});

it("shows its labels in the interface language", async () => {
  await i18n.changeLanguage("en");
  try {
    render(
      <TermTranslateDialog
        open
        entries={entries}
        selectedIds={[]}
        targetLanguage="fr"
        projectId="p1"
        providerConfig={provider}
        onOpenChange={vi.fn()}
        onDone={vi.fn()}
      />,
    );
    expect(
      screen.getByRole("dialog", { name: "Translate terms" }),
    ).toHaveTextContent("Each validated FR translation");
    expect(
      screen.getByRole("combobox", { name: "Selection" }),
    ).toHaveTextContent("Untranslated only");
    expect(screen.getByRole("combobox", { name: "Scope" })).toHaveTextContent(
      "Active project",
    );
    expect(screen.getByText("Prompt estimate")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Translate" })).toBeEnabled();
  } finally {
    await i18n.changeLanguage("fr");
  }
});

it("explains that the project is busy", async () => {
  let doneHandler: ((payload: Parameters<
    Parameters<typeof terminologyApi.onTranslateDone>[0]
  >[0]) => void) | undefined;
  vi.spyOn(terminologyApi, "onTranslateProgress").mockResolvedValue(() => {});
  vi.spyOn(terminologyApi, "onTranslateDone").mockImplementation(
    async (handler) => {
      doneHandler = handler;
      return () => {};
    },
  );
  vi.spyOn(terminologyApi, "translate").mockResolvedValue({ jobId: "job" });
  const error = vi.spyOn(toast, "error");
  render(
    <TermTranslateDialog
      open
      entries={entries}
      selectedIds={[]}
      targetLanguage="en"
      projectId="p1"
      providerConfig={provider}
      onOpenChange={vi.fn()}
      onDone={vi.fn()}
    />,
  );
  await userEvent.click(screen.getByRole("button", { name: "Traduire" }));
  await waitFor(() => expect(doneHandler).toBeDefined());
  doneHandler?.({ jobId: "job", summary: null, error: "project_busy: x" });
  expect(error).toHaveBeenCalledWith(fr.lockErrors.projectBusy);
});

it("translates with the server written by another program", async () => {
  disk.provider_url = "https://pod.example/v1";
  vi.spyOn(terminologyApi, "onTranslateProgress").mockResolvedValue(() => {});
  vi.spyOn(terminologyApi, "onTranslateDone").mockResolvedValue(() => {});
  const translate = vi
    .spyOn(terminologyApi, "translate")
    .mockResolvedValue({ jobId: "job" });
  translate.mockClear();
  render(
    <TermTranslateDialog
      open
      entries={entries}
      selectedIds={[]}
      targetLanguage="en"
      projectId="p1"
      providerConfig={provider}
      onOpenChange={vi.fn()}
      onDone={vi.fn()}
    />,
  );
  await userEvent.click(screen.getByRole("button", { name: "Traduire" }));
  await waitFor(() => expect(translate).toHaveBeenCalled());
  expect(translate.mock.calls[0][0].providerConfig.url).toBe(
    "https://pod.example/v1",
  );
  delete disk.provider_url;
});
