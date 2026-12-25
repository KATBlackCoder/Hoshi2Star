import { beforeEach, describe, expect, it, vi } from "vitest";

// In-memory stand-in for @tauri-apps/plugin-store — one map per STORE_FILE.
const storeData = new Map<string, unknown>();
// The file on disk. As in the plugin, `set` only changes the copy in memory,
// `save` writes all of it and `reload` reads the file again.
let disk: Record<string, unknown> | null = null;
// Reads in flight, and the most seen at once (sequential reads → 1).
const reads = { pending: 0, maxPending: 0 };
let unreadable = false;
vi.mock("@tauri-apps/plugin-store", () => ({
  load: vi.fn(async () => ({
    get: async (key: string) => {
      if (unreadable) throw new Error("store unavailable");
      reads.pending += 1;
      reads.maxPending = Math.max(reads.maxPending, reads.pending);
      await new Promise((resolve) => setTimeout(resolve, 0));
      reads.pending -= 1;
      return storeData.get(key);
    },
    set: async (key: string, value: unknown) => {
      storeData.set(key, value);
    },
    save: async () => {
      disk = Object.fromEntries(storeData);
    },
    reload: async (options?: { ignoreDefaults?: boolean }) => {
      if (!disk) throw new Error("No such file or directory");
      if (options?.ignoreDefaults) storeData.clear();
      for (const [key, value] of Object.entries(disk)) {
        storeData.set(key, value);
      }
    },
  })),
}));

import {
  DEFAULT_SETTINGS,
  freshProviderConfig,
  useSettingsStore,
} from "@/stores/settings";
import { useLlmStore } from "@/stores/llm";
import { DEFAULT_OLLAMA_MODEL } from "@/lib/constants";

const initialSettings = useSettingsStore.getState();
const initialLlm = useLlmStore.getState();

beforeEach(() => {
  storeData.clear();
  disk = null;
  unreadable = false;
  reads.pending = 0;
  reads.maxPending = 0;
  useSettingsStore.setState(initialSettings, true);
  useLlmStore.setState(initialLlm, true);
});

describe("settings store", () => {
  it("defaults use the unified model constant", () => {
    expect(DEFAULT_SETTINGS.ollamaModel).toBe(DEFAULT_OLLAMA_MODEL);
    expect(useSettingsStore.getState().settings).toEqual(DEFAULT_SETTINGS);
  });

  it("loadSettings falls back to defaults when the store file is empty", async () => {
    await useSettingsStore.getState().loadSettings();
    expect(useSettingsStore.getState().settings).toEqual(DEFAULT_SETTINGS);
  });

  it("loadSettings reads every key in parallel (audit I7)", async () => {
    await useSettingsStore.getState().loadSettings();
    // 12 settings + the 2 legacy fallbacks (ollama_url, ollama_model).
    expect(reads.maxPending).toBe(14);
  });

  it("loadSettings prefers the provider keys over the legacy Ollama keys", async () => {
    storeData.set("ollama_url", "http://legacy:11434");
    storeData.set("ollama_model", "legacy:1b");
    await useSettingsStore.getState().loadSettings();
    expect(useSettingsStore.getState().settings).toMatchObject({
      ollamaUrl: "http://legacy:11434",
      ollamaModel: "legacy:1b",
    });

    storeData.set("provider_url", "http://new:11434");
    storeData.set("provider_model", "new:7b");
    await useSettingsStore.getState().loadSettings();
    expect(useSettingsStore.getState().settings).toMatchObject({
      ollamaUrl: "http://new:11434",
      ollamaModel: "new:7b",
    });
  });

  it("saveSettings persists the draft and pushes providerConfig into the llm store", async () => {
    const draft = {
      ...DEFAULT_SETTINGS,
      providerId: "huggingface" as const,
      ollamaUrl: "https://pod.example:11434",
      ollamaModel: "custom:7b",
      apiKey: "secret-memory-only",
      batchSize: 5,
      resourceProfile: "eco" as const,
    };
    await useSettingsStore.getState().saveSettings(draft);

    expect(useSettingsStore.getState().settings).toEqual(draft);
    expect(storeData.get("provider_id")).toBe("huggingface");
    expect(storeData.get("provider_model")).toBe("custom:7b");
    expect(storeData.get("resource_profile")).toBe("eco");
    expect(storeData.has("api_key")).toBe(false);
    expect(storeData.get("default_source_lang")).toBe("ja");
    expect(storeData.get("default_target_lang")).toBe("fr");
    expect(storeData.get("developer_tools")).toBe(false);

    // The llm store must reflect the saved settings immediately.
    const cfg = useLlmStore.getState().providerConfig;
    expect(cfg.url).toBe("https://pod.example:11434");
    expect(cfg.model).toBe("custom:7b");
    expect(cfg.providerId).toBe("huggingface");
    expect(cfg.apiKey).toBe("secret-memory-only");
    expect(cfg.batchSize).toBe(5);
    expect(cfg.resourceProfile).toBe("eco");
  });

  it("loadSettings restores persisted values over defaults", async () => {
    storeData.set("ollama_model", "persisted:3b");
    storeData.set("batch_size", 7);
    storeData.set("resource_profile", "fast");
    storeData.set("default_source_lang", "ko");
    storeData.set("default_target_lang", "fr");
    storeData.set("developer_tools", true);
    await useSettingsStore.getState().loadSettings();

    const s = useSettingsStore.getState().settings;
    expect(s.ollamaModel).toBe("persisted:3b");
    expect(s.batchSize).toBe(7);
    expect(s.resourceProfile).toBe("fast");
    expect(s.defaultSourceLang).toBe("ko");
    expect(s.defaultTargetLang).toBe("fr");
    expect(s.developerTools).toBe(true);
    expect(s.ollamaUrl).toBe(DEFAULT_SETTINGS.ollamaUrl); // absent → défaut
    expect(useLlmStore.getState().providerConfig.model).toBe("persisted:3b");
    expect(useLlmStore.getState().providerConfig.resourceProfile).toBe("fast");
  });
});

// Plan CL (CL-3): the command-line tool writes the same file while the app is
// open, and the plugin keeps its own copy in memory.
describe("settings changed by another program", () => {
  /** The app has saved its settings once; `changes` then come from outside. */
  async function changedElsewhere(changes: Record<string, unknown>) {
    await useSettingsStore.getState().saveSettings({ ...DEFAULT_SETTINGS });
    disk = { ...disk, ...changes };
  }

  it("loadSettings reads the file again", async () => {
    await changedElsewhere({ batch_size: 4, rest_every_mins: 60 });
    await useSettingsStore.getState().loadSettings();
    expect(useSettingsStore.getState().settings).toMatchObject({
      batchSize: 4,
      restEveryMins: 60,
    });
  });

  it("saveSettings keeps them, and the keys the app does not know", async () => {
    // `games_dir`: the games folder of the menu of hoshi2star-cli.
    await changedElsewhere({ batch_size: 4, games_dir: "/home/me/Games" });
    const draft = {
      ...useSettingsStore.getState().settings,
      theme: "light" as const,
    };
    await useSettingsStore.getState().saveSettings(draft);

    expect(disk).toMatchObject({
      theme: "light",
      batch_size: 4,
      games_dir: "/home/me/Games",
    });
    expect(useSettingsStore.getState().settings.batchSize).toBe(4);
    expect(useLlmStore.getState().providerConfig.batchSize).toBe(4);
  });

  it("what the user changes here wins", async () => {
    await changedElsewhere({ batch_size: 4 });
    await useSettingsStore.getState().saveSettings({
      ...useSettingsStore.getState().settings,
      batchSize: 12,
    });
    expect(disk).toMatchObject({ batch_size: 12 });
  });

  it("never mixes two servers, nor sends a key to the other one", async () => {
    await changedElsewhere({
      provider_id: "custom",
      provider_url: "https://pod.example/v1",
      provider_model: "pod-model",
    });
    const current = useSettingsStore.getState().settings;

    // Another setting changed here: the external server is adopted whole,
    // without the key typed for the previous one.
    await useSettingsStore
      .getState()
      .saveSettings({ ...current, batchSize: 5, apiKey: "secret" });
    expect(useSettingsStore.getState().settings).toMatchObject({
      providerId: "custom",
      ollamaUrl: "https://pod.example/v1",
      ollamaModel: "pod-model",
      apiKey: "",
    });
    expect(useLlmStore.getState().providerConfig.apiKey).toBeUndefined();

    // The model changed here: the server of the draft is written whole.
    disk = { ...disk, provider_url: "https://other.example/v1" };
    await useSettingsStore.getState().saveSettings({
      ...useSettingsStore.getState().settings,
      ollamaModel: "mine",
    });
    expect(disk).toMatchObject({
      provider_url: "https://pod.example/v1",
      provider_model: "mine",
    });
  });
});

describe("automatic rest", () => {
  it("defaults to 20 min of work and 3 min of rest", () => {
    expect(DEFAULT_SETTINGS).toMatchObject({ restEveryMins: 20, restMins: 3 });
  });

  it("saveRestPauses writes these two keys and nothing else", async () => {
    await useSettingsStore.getState().saveSettings({ ...DEFAULT_SETTINGS });
    disk = { ...disk, batch_size: 4 };
    await useSettingsStore.getState().saveRestPauses(45, 0);
    expect(disk).toMatchObject({
      rest_every_mins: 45,
      rest_mins: 0,
      batch_size: 4,
    });
    expect(useSettingsStore.getState().settings).toMatchObject({
      restEveryMins: 45,
      restMins: 0,
    });
  });

  it("restores them, zero included", async () => {
    storeData.set("rest_every_mins", 45);
    storeData.set("rest_mins", 0);
    await useSettingsStore.getState().loadSettings();
    expect(useSettingsStore.getState().settings).toMatchObject({
      restEveryMins: 45,
      restMins: 0,
    });
  });
});

describe("settings read again before a run", () => {
  const POD = {
    provider_id: "custom",
    provider_url: "https://pod.example/v1",
    provider_model: "pod-model",
  };

  it("returns the server written by another program", async () => {
    await useSettingsStore.getState().saveSettings({ ...DEFAULT_SETTINGS });
    disk = { ...disk, ...POD };
    expect(await freshProviderConfig()).toMatchObject({
      providerId: "custom",
      url: "https://pod.example/v1",
      model: "pod-model",
    });
  });

  it("keeps the API key for the same server, forgets it for another", async () => {
    await useSettingsStore
      .getState()
      .saveSettings({ ...DEFAULT_SETTINGS, apiKey: "secret" });

    disk = { ...disk, provider_model: "other-model" };
    expect(await freshProviderConfig()).toMatchObject({
      model: "other-model",
      apiKey: "secret",
    });

    disk = { ...disk, ...POD };
    expect((await freshProviderConfig()).apiKey).toBeUndefined();
    expect(useSettingsStore.getState().settings.apiKey).toBe("");
  });

  it("falls back to the settings in memory when the file is unreadable", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    await useSettingsStore.getState().saveSettings({
      ...DEFAULT_SETTINGS,
      ollamaModel: "mine",
      apiKey: "secret",
    });
    unreadable = true;
    expect(await freshProviderConfig()).toMatchObject({
      model: "mine",
      apiKey: "secret",
    });
    warn.mockRestore();
  });

  it("does not lose the pauses being saved at the same time", async () => {
    await useSettingsStore.getState().saveSettings({ ...DEFAULT_SETTINGS });
    await Promise.all([
      useSettingsStore.getState().saveRestPauses(45, 0),
      freshProviderConfig(),
    ]);
    expect(disk).toMatchObject({ rest_every_mins: 45, rest_mins: 0 });
    expect(useSettingsStore.getState().settings).toMatchObject({
      restEveryMins: 45,
      restMins: 0,
    });
  });
});

describe("model picked automatically", () => {
  it("is saved, but never over a server changed by another program", async () => {
    await useSettingsStore.getState().saveSettings({ ...DEFAULT_SETTINGS });
    const before = useSettingsStore.getState().settings;
    const draft = { ...before, ollamaModel: "first-of-the-list" };

    await useSettingsStore
      .getState()
      .saveSettings(draft, { before, automaticModel: true });
    expect(disk).toMatchObject({ provider_model: "first-of-the-list" });

    disk = {
      ...disk,
      provider_url: "https://pod.example/v1",
      provider_model: "pod-model",
    };
    const next = useSettingsStore.getState().settings;
    await useSettingsStore
      .getState()
      .saveSettings(
        { ...next, ollamaModel: "again" },
        { before: next, automaticModel: true },
      );
    expect(disk).toMatchObject({
      provider_url: "https://pod.example/v1",
      provider_model: "pod-model",
    });
  });
});
