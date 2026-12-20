import { apiInvoke } from "./client";

export type HistoryImportResult = {
  imported: number;
  skipped: number;
  detectedFormat: string;
  firstConversationId: string | null;
  titles: string[];
};

/** Auto-detect ChatGPT / Claude / xfai / Chatbox / DeepSeek-like / generic JSON / MD. */
export function importHistory(
  path?: string,
  formatHint?: string,
): Promise<HistoryImportResult> {
  return apiInvoke("import_history", {
    input: {
      path: path ?? null,
      formatHint: formatHint ?? "auto",
    },
  });
}
