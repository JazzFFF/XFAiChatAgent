import { apiInvoke } from "./client";

export type Attachment = {
  id: string;
  conversationId: string;
  messageId: string | null;
  fileName: string;
  mime: string | null;
  sizeBytes: number;
  textExtract: string | null;
  createdAt: string;
};

export function attachmentAdd(conversationId: string): Promise<Attachment> {
  return apiInvoke("attachment_add", {
    input: { conversationId, path: null },
  });
}

export function attachmentList(conversationId: string): Promise<Attachment[]> {
  return apiInvoke("attachment_list", { conversationId });
}

export function attachmentDelete(id: string): Promise<void> {
  return apiInvoke("attachment_delete", { id });
}
