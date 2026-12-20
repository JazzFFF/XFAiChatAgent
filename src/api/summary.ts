import { apiInvoke } from "./client";

export type SummarizeResult = {
  summary: string;
  conversationId: string;
  summaryInstruction?: string | null;
};

export function conversationSummarize(
  conversationId: string,
  modelRef?: string,
  instruction?: string | null,
  locale?: "zh" | "en",
): Promise<SummarizeResult> {
  return apiInvoke("conversation_summarize", {
    input: {
      conversationId,
      modelRef: modelRef ?? null,
      instruction: instruction?.trim() ? instruction.trim() : null,
      locale: locale ?? "zh",
    },
  });
}

export function conversationGetSummary(
  conversationId: string,
): Promise<string | null> {
  return apiInvoke("conversation_get_summary", { conversationId });
}
