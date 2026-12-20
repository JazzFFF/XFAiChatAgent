import { apiInvoke } from "./client";
import {
  importHistory,
  type HistoryImportResult,
} from "./historyImport";

/** @deprecated Prefer `importHistory`; kept for callers that force ChatGPT. */
export type ChatGptImportResult = HistoryImportResult;

export function importChatgpt(path?: string): Promise<ChatGptImportResult> {
  return apiInvoke("import_chatgpt", {
    input: { path: path ?? null },
  });
}

export { importHistory };
