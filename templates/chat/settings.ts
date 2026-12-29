import { signal, Storage } from "nsh";
import { demoModel } from "./model/demo";
import { type Endpoint, openAiCompatible } from "./model/openai";
import type { Model } from "./model/types";

export type Settings = { provider: "demo" | "openai"; url: string; model: string };

const KEY = "settings";

const DEFAULTS: Settings = { provider: "demo", url: "http://localhost:11434/v1", model: "qwen3" };

export const settings = signal<Settings>(DEFAULTS);

export const apiKey = signal("");

export async function loadSettings() {
  const saved = await Storage.getItem(KEY);
  if (saved) settings.set({ ...DEFAULTS, ...JSON.parse(saved) });
}

export async function saveSettings(next: Settings, key: string) {
  settings.set(next);
  apiKey.set(key);
  await Storage.setItem(KEY, JSON.stringify(next));
}

export function currentModel(): Model {
  const { provider, url, model } = settings();
  const endpoint: Endpoint = { url, model, key: apiKey() };
  return provider === "demo" ? demoModel : openAiCompatible(endpoint);
}
