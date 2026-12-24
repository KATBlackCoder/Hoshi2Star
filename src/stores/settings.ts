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
import type { ResourceProfile } from "@/lib/types";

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

/** `draft` where the user changed something, `onDisk` everywhere else. */
function mergeSettings(
  before: AppSettings,
  draft: AppSettings,
  onDisk: AppSettings,
): AppSettings {
  const changed = (field: StoredField) => draft[field] !== before[field];
  const serverChanged = SERVER_FIELDS.some(changed);
  const kept = STORED_FIELDS.filter((field) =>
    SERVER_FIELDS.includes(field) ? serverChanged : changed(field),
  );
  const merged: AppSettings = {
    ...onDisk,
    ...Object.fromEntries(kept.map((field) => [field, draft[field]])),
  };
  // The key was typed for the server of the draft: never send it to another.
  const sameServer =
    merged.providerId === draft.providerId &&
    merged.ollamaUrl === draft.ollamaUrl;
  return { ...merged, apiKey: sameServer ? draft.apiKey : "" };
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

interface SettingsState {
  settings: AppSettings;
  loadSettings: () => Promise<void>;
  /** Save what `draft` changes; keep what another program changed. */
  saveSettings: (draft: AppSettings) => Promise<void>;
  /** Remember the pauses chosen in "Translate all". */
  saveRestPauses: (restEveryMins: number, restMins: number) => Promise<void>;
}

export const useSettingsStore = create<SettingsState>()((set, get) => ({
  settings: { ...DEFAULT_SETTINGS },

  loadSettings: async () => {
    const settings = await readSettings(await openStore());
    set({ settings });
    applySettings(settings);
  },

  saveSettings: async (draft: AppSettings) => {
    const store = await openStore();
    const settings = mergeSettings(
      get().settings,
      draft,
      await readSettings(store),
    );
    for (const field of STORED_FIELDS) {
      await store.set(STORE_KEYS[field], settings[field]);
    }
    await store.save();

    set({ settings });
    applySettings(settings);
  },

  saveRestPauses: async (restEveryMins, restMins) => {
    set((state) => ({
      settings: { ...state.settings, restEveryMins, restMins },
    }));
    const store = await openStore();
    await store.set(STORE_KEYS.restEveryMins, restEveryMins);
    await store.set(STORE_KEYS.restMins, restMins);
    await store.save();
  },
}));

// Selector
export const useSettings = () => useSettingsStore((s) => s.settings);
