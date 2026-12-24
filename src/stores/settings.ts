import { create } from "zustand";
import { load, type Store } from "@tauri-apps/plugin-store";
import i18n from "i18next";
import { useLlmStore } from "@/stores/llm";
import {
  DEFAULT_BATCH_SIZE,
  DEFAULT_OLLAMA_MODEL,
  DEFAULT_OLLAMA_URL,
  type ProviderId,
} from "@/lib/constants";
import type { ProviderConfig, ResourceProfile } from "@/lib/types";

// ---------------------------------------------------------------------------
// Types & constants
// ---------------------------------------------------------------------------

export type Theme = "light" | "dark";
export type Language = "fr" | "en";

export interface AppSettings {
  providerId: ProviderId;
  ollamaUrl: string;
  ollamaModel: string;
  /** Kept in Zustand memory only; never written to plugin-store. */
  apiKey: string;
  batchSize: number;
  resourceProfile: ResourceProfile;
  theme: Theme;
  language: Language;
  defaultSourceLang: string;
  defaultTargetLang: string;
  /** Hidden by default; exposes diagnostics that are not part of the core flow. */
  developerTools: boolean;
  /** Automatic rest of "Translate all": minutes of work before a rest… */
  restEveryMins: number;
  /** …and length of a rest; 0 disables it. */
  restMins: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  providerId: "ollama",
  ollamaUrl: DEFAULT_OLLAMA_URL,
  ollamaModel: DEFAULT_OLLAMA_MODEL,
  apiKey: "",
  batchSize: DEFAULT_BATCH_SIZE,
  resourceProfile: "balanced",
  theme: "dark",
  language: "fr",
  defaultSourceLang: "ja",
  defaultTargetLang: "fr",
  developerTools: false,
  restEveryMins: 20,
  restMins: 3,
};

const STORE_FILE = "settings.json";

// ---------------------------------------------------------------------------
// DOM helper — exported for modal preview
// ---------------------------------------------------------------------------

export function applyThemeToDom(theme: Theme) {
  document.documentElement.classList.toggle("dark", theme === "dark");
}

// ---------------------------------------------------------------------------
// Store
// ---------------------------------------------------------------------------

/** Keys of `settings.json`, shared with the command-line tool. */
const STORE_KEYS = {
  providerId: "provider_id",
  ollamaUrl: "provider_url",
  ollamaModel: "provider_model",
  batchSize: "batch_size",
  resourceProfile: "resource_profile",
  theme: "theme",
  language: "language",
  defaultSourceLang: "default_source_lang",
  defaultTargetLang: "default_target_lang",
  developerTools: "developer_tools",
  restEveryMins: "rest_every_mins",
  restMins: "rest_mins",
} as const satisfies Record<Exclude<keyof AppSettings, "apiKey">, string>;

type StoredField = keyof typeof STORE_KEYS;

const STORED_FIELDS = Object.keys(STORE_KEYS) as StoredField[];

/** A server is only meaningful as a whole: never half of two of them. */
const SERVER_FIELDS: StoredField[] = ["providerId", "ollamaUrl", "ollamaModel"];

/**
 * The settings file as it is on disk now. The plugin keeps its own copy in
 * memory: without `reload`, a change made by another program (the
 * command-line tool) would be ignored, then overwritten by the next save.
 */
async function openStore(): Promise<Store> {
  const store = await load(STORE_FILE, { defaults: {}, autoSave: false });
  try {
    await store.reload({ ignoreDefaults: true });
  } catch {
    // No file yet (first launch): the empty copy in memory is right.
  }
  return store;
}

async function readSettings(store: Store): Promise<AppSettings> {
  // Independent reads: issued together rather than one IPC round trip
  // after the other.
  const [legacyUrl, legacyModel, ...values] = await Promise.all([
    store.get<string>("ollama_url"),
    store.get<string>("ollama_model"),
    ...STORED_FIELDS.map((field) => store.get(STORE_KEYS[field])),
  ]);
  const stored = Object.fromEntries(
    STORED_FIELDS.map((field, index) => [field, values[index]] as const).filter(
      ([, value]) => value !== undefined && value !== null,
    ),
  ) as Partial<AppSettings>;
  return {
    ...DEFAULT_SETTINGS,
    ...(legacyUrl ? { ollamaUrl: legacyUrl } : {}),
    ...(legacyModel ? { ollamaModel: legacyModel } : {}),
    ...stored,
    apiKey: "",
  };
}

/** Same server: the one an API key was typed for. */
function sameServer(a: AppSettings, b: AppSettings): boolean {
  return a.providerId === b.providerId && a.ollamaUrl === b.ollamaUrl;
}

/** What a draft of the settings started from. */
export interface DraftOrigin {
  /** The settings the draft was copied from. */
  before: AppSettings;
  /** The model of the draft was picked by the app, not by the user. */
  automaticModel?: boolean;
}

/**
 * `draft` where the user changed something since `before`, `onDisk`
 * everywhere else. A model picked by the app is no choice of the user: it is
 * kept only while the server on disk is still the one it was picked for.
 */
export function mergeSettings(
  draft: AppSettings,
  onDisk: AppSettings,
  { before, automaticModel = false }: DraftOrigin,
): AppSettings {
  const changed = (field: StoredField) => draft[field] !== before[field];
  const serverKept =
    SERVER_FIELDS.some(
      (field) => changed(field) && !(automaticModel && field === "ollamaModel"),
    ) || SERVER_FIELDS.every((field) => onDisk[field] === before[field]);
  const kept = STORED_FIELDS.filter((field) =>
    SERVER_FIELDS.includes(field) ? serverKept : changed(field),
  );
  const merged: AppSettings = {
    ...onDisk,
    ...Object.fromEntries(kept.map((field) => [field, draft[field]])),
  };
  // The key was typed for the server of the draft: never send it to another.
  return { ...merged, apiKey: sameServer(merged, draft) ? draft.apiKey : "" };
}

/** Make `settings` effective: theme, language and LLM provider. */
function applySettings(settings: AppSettings) {
  applyThemeToDom(settings.theme);
  void i18n.changeLanguage(settings.language);
  useLlmStore.getState().setProviderConfig({
    providerId: settings.providerId,
    url: settings.ollamaUrl,
    model: settings.ollamaModel,
    apiKey: settings.apiKey.trim() || undefined,
    batchSize: settings.batchSize,
    resourceProfile: settings.resourceProfile,
  });
}

let storeQueue: Promise<unknown> = Promise.resolve();

/**
 * Run `task` once the previous one is over. All of them share the plugin's
 * copy of the file: a `reload` between the `set` and the `save` of another
 * task would drop what it is writing.
 */
function inStoreOrder<T>(task: () => Promise<T>): Promise<T> {
  const run = storeQueue.then(task);
  storeQueue = run.catch(() => undefined);
  return run;
}

interface SettingsState {
  settings: AppSettings;
  /** Read the file again. The API key in memory stays with its server. */
  loadSettings: () => Promise<void>;
  /**
   * Save what `draft` changes; keep what another program changed. Without
   * `origin`, the draft is taken as a copy of the current settings.
   */
  saveSettings: (draft: AppSettings, origin?: DraftOrigin) => Promise<void>;
  /** Remember the pauses chosen in "Translate all". */
  saveRestPauses: (restEveryMins: number, restMins: number) => Promise<void>;
}

export const useSettingsStore = create<SettingsState>()((set, get) => ({
  settings: { ...DEFAULT_SETTINGS },

  loadSettings: () =>
    inStoreOrder(async () => {
      const onDisk = await readSettings(await openStore());
      const current = get().settings;
      const settings = {
        ...onDisk,
        apiKey: sameServer(onDisk, current) ? current.apiKey : "",
      };
      set({ settings });
      applySettings(settings);
    }),

  saveSettings: (draft, origin = { before: get().settings }) =>
    inStoreOrder(async () => {
      const store = await openStore();
      const settings = mergeSettings(draft, await readSettings(store), origin);
      for (const field of STORED_FIELDS) {
        await store.set(STORE_KEYS[field], settings[field]);
      }
      await store.save();

      set({ settings });
      applySettings(settings);
    }),

  saveRestPauses: (restEveryMins, restMins) => {
    set((state) => ({
      settings: { ...state.settings, restEveryMins, restMins },
    }));
    return inStoreOrder(async () => {
      const store = await openStore();
      await store.set(STORE_KEYS.restEveryMins, restEveryMins);
      await store.set(STORE_KEYS.restMins, restMins);
      await store.save();
    });
  },
}));

/**
 * Read the settings again, as another program may have changed them. Never
 * fails: the settings in memory remain valid when the file cannot be read.
 */
export async function refreshSettings(): Promise<AppSettings> {
  try {
    await useSettingsStore.getState().loadSettings();
  } catch (error) {
    console.warn("[h2s] settings not read again:", error);
  }
  return useSettingsStore.getState().settings;
}

/** The LLM server to use now: call it right before starting a job. */
export async function freshProviderConfig(): Promise<ProviderConfig> {
  await refreshSettings();
  return useLlmStore.getState().providerConfig;
}

// Selector
export const useSettings = () => useSettingsStore((s) => s.settings);
