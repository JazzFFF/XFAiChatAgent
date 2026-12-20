import { apiInvoke } from "./client";

export type ExportResult = { path: string };
export type ImportResult = { conversationId: string; title: string };

export function exportMarkdown(conversationId: string): Promise<ExportResult> {
  return apiInvoke("export_markdown", {
    input: { conversationId },
  });
}

export function exportJson(conversationId: string): Promise<ExportResult> {
  return apiInvoke("export_json", {
    input: { conversationId },
  });
}

export function exportMessageMarkdown(messageId: string): Promise<ExportResult> {
  return apiInvoke("export_message_markdown", {
    input: { messageId },
  });
}

/** Printable HTML — open in browser and Print → Save as PDF (CJK-safe). */
export function exportPdf(conversationId: string): Promise<ExportResult> {
  return apiInvoke("export_pdf", {
    input: { conversationId },
  });
}

export function importConversation(): Promise<ImportResult> {
  return apiInvoke("import_conversation", { input: {} });
}
