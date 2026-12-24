import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { beforeEach, describe, expect, it, vi } from "vitest";

// The settings file, and a gate that holds its reading back.
const file = vi.hoisted(() => ({
  disk: {} as Record<string, unknown>,
  gate: Promise.resolve(),
}));
vi.mock("@tauri-apps/plugin-store", () => ({
  load: async () => ({
    reload: () => file.gate,
    get: async (key: string) => file.disk[key],
    set: async (key: string, value: unknown) => {
      file.disk[key] = value;
    },
    save: async () => {},
  }),
}));
vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

import { SettingsModal } from "@/components/settings/SettingsModal";
import i18n from "@/lib/i18n";
import type { ProviderConfig } from "@/lib/types";
import { DEFAULT_SETTINGS, useSettingsStore } from "@/stores/settings";

const POD = {
  provider_id: "custom",
  provider_url: "https://pod.example/v1",
  provider_model: "pod-model",
};
let models: string[];
let asked: ProviderConfig[];

beforeEach(() => {
  file.disk = {};
  file.gate = Promise.resolve();
  models = [];
  asked = [];
  useSettingsStore.setState({ settings: { ...DEFAULT_SETTINGS } });
  mockIPC((command, args) => {
    if (command !== "get_provider_models") {
      throw new Error(`unexpected command: ${command}`);
    }
    asked.push((args as { providerConfig: ProviderConfig }).providerConfig);
    return models;
  });
});

const url = () => screen.getByLabelText(i18n.t("settings.llm.urlLabel"));
const save = () =>
  userEvent.click(
    screen.getByRole("button", { name: i18n.t("settings.save") }),
  );

describe("SettingsModal — settings changed by another program", () => {
  it("shows them at opening and asks that server for its models", async () => {
    file.disk = { ...POD };
    render(<SettingsModal open onClose={vi.fn()} />);
    await waitFor(() => expect(url()).toHaveValue("https://pod.example/v1"));
    await waitFor(() => expect(asked).toHaveLength(1));
    expect(asked[0]).toMatchObject({
      url: "https://pod.example/v1",
      model: "pod-model",
    });
  });

  it("keeps what the user typed before the file was read", async () => {
    let open = () => {};
    file.gate = new Promise<void>((resolve) => {
      open = resolve;
    });
    file.disk = { ...POD, batch_size: 4 };
    render(<SettingsModal open onClose={vi.fn()} />);
    await userEvent.clear(url());
    await userEvent.type(url(), "http://typed:1234/v1");
    await act(async () => open());
    await waitFor(() =>
      expect(useSettingsStore.getState().settings.batchSize).toBe(4),
    );
    expect(url()).toHaveValue("http://typed:1234/v1");

    await save();
    await waitFor(() =>
      expect(file.disk).toMatchObject({
        provider_url: "http://typed:1234/v1",
        batch_size: 4,
      }),
    );
  });

  it("saving before the file was read keeps the external server", async () => {
    let open = () => {};
    file.gate = new Promise<void>((resolve) => {
      open = resolve;
    });
    file.disk = { ...POD };
    const onClose = vi.fn();
    render(<SettingsModal open onClose={onClose} />);
    await save();
    await act(async () => open());
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(file.disk).toMatchObject(POD);
  });

  it("a model picked automatically does not bring the old server back", async () => {
    models = ["only-model"];
    const onClose = vi.fn();
    render(<SettingsModal open onClose={onClose} />);
    await waitFor(() => expect(asked).toHaveLength(1));
    await screen.findByText(/only-model/);

    file.disk = { ...file.disk, ...POD };
    await save();
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(file.disk).toMatchObject(POD);
  });
});
