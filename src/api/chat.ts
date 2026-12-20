import { apiInvoke } from "./client";

export type ChatStartResult = {
  userMsgId: string;
  assistantMsgId: string;
};

export type Message = {
  id: string;
  conversationId: string;
  role: string;
  content: string;
  parentId: string | null;
  status: string;
  errorJson: string | null;
  createdAt: string;
};

export type SiblingInfo = {
  siblings: Message[];
  index: number;
};

export type ChatChunkEvent = { msgId: string; delta: string };
export type ChatDoneEvent = { msgId: string; usage?: unknown };
export type ChatErrorEvent = { msgId: string; code: string; message: string };
export type ChatTrimEvent = {
  msgId: string;
  conversationId: string;
  dropped: number;
};

export function chatStart(input: {
  conversationId: string;
  content: string;
  modelRef?: string;
  withSearch?: boolean;
}): Promise<ChatStartResult> {
  return apiInvoke("chat_start", { input });
}

export function chatStop(assistantMsgId: string): Promise<void> {
  return apiInvoke("chat_stop", { assistantMsgId });
}

export function messageList(
  conversationId: string,
  branch: "active" | "all" = "active",
): Promise<Message[]> {
  return apiInvoke("message_list", { conversationId, branch });
}

export function messageUpdate(id: string, content: string): Promise<Message> {
  return apiInvoke("message_update", { input: { id, content } });
}

export function messageDelete(id: string): Promise<void> {
  return apiInvoke("message_delete", { id });
}

export function messageResend(input: {
  id: string;
  content?: string;
  modelRef?: string;
}): Promise<ChatStartResult> {
  return apiInvoke("message_resend", { input });
}

export function messageBranch(input: {
  messageId: string;
  content: string;
  modelRef?: string;
}): Promise<ChatStartResult> {
  return apiInvoke("message_branch", { input });
}

export function messageSiblings(messageId: string): Promise<SiblingInfo> {
  return apiInvoke("message_siblings", { messageId });
}

export function conversationSetLeaf(
  conversationId: string,
  leafId: string,
): Promise<void> {
  return apiInvoke("conversation_set_leaf", {
    input: { conversationId, leafId },
  });
}
