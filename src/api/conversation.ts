import { apiInvoke } from "./client";
import type { Tag } from "./tag";

export type Folder = {
  id: string;
  name: string;
  parentId: string | null;
  sortOrder: number;
};

export type Conversation = {
  id: string;
  title: string;
  folderId: string | null;
  modelRef: string | null;
  characterId: string | null;
  systemPrompt: string | null;
  paramsJson: string | null;
  pinned: boolean;
  createdAt: string;
  updatedAt: string;
  tags?: Tag[];
  summary?: string | null;
  activeLeafId?: string | null;
  summaryInstruction?: string | null;
};

export type ConversationPage = {
  items: Conversation[];
  total: number;
  page: number;
  pageSize: number;
};

export function folderList(): Promise<Folder[]> {
  return apiInvoke("folder_list");
}

export function folderCreate(input: {
  name: string;
  parentId?: string | null;
  sortOrder?: number;
}): Promise<Folder> {
  return apiInvoke("folder_create", { input });
}

export function folderUpdate(input: {
  id: string;
  name?: string;
  parentId?: string | null;
  sortOrder?: number;
}): Promise<Folder> {
  return apiInvoke("folder_update", { input });
}

export function folderDelete(id: string): Promise<void> {
  return apiInvoke("folder_delete", { id });
}

export function conversationList(query: {
  q?: string;
  folderId?: string | null;
  tagId?: string | null;
  page?: number;
  pageSize?: number;
}): Promise<ConversationPage> {
  return apiInvoke("conversation_list", { query });
}

export function conversationGet(id: string): Promise<Conversation> {
  return apiInvoke("conversation_get", { id });
}

export function conversationCreate(input: {
  title?: string;
  folderId?: string | null;
}): Promise<Conversation> {
  return apiInvoke("conversation_create", { input });
}

export function conversationUpdate(input: {
  id: string;
  title?: string;
  folderId?: string | null;
  modelRef?: string;
  pinned?: boolean;
  summaryInstruction?: string | null;
}): Promise<Conversation> {
  return apiInvoke("conversation_update", { input });
}

export function conversationDelete(id: string): Promise<void> {
  return apiInvoke("conversation_delete", { id });
}

export type ChatParams = {
  temperature?: number;
  topP?: number;
  topK?: number;
  frequencyPenalty?: number;
  presencePenalty?: number;
  maxTokens?: number;
  contextWindow?: number;
};

export function conversationSetParams(
  id: string,
  params: ChatParams,
): Promise<Conversation> {
  return apiInvoke("conversation_set_params", { input: { id, params } });
}
