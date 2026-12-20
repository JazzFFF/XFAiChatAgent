import { apiInvoke } from "./client";

export function settingsGet<T = unknown>(key: string): Promise<T | null> {
  return apiInvoke("settings_get", { key });
}

export function settingsSet(key: string, value: unknown): Promise<void> {
  return apiInvoke("settings_set", { input: { key, value } });
}

export type WebSearchHit = {
  title: string;
  snippet: string;
  url: string;
};

export type WebSearchResult = {
  query: string;
  hits: WebSearchHit[];
  provider: string;
};

export function webSearch(query: string): Promise<WebSearchResult> {
  return apiInvoke("web_search", { input: { query } });
}
