import { apiInvoke } from "./client";

export type Tag = {
  id: string;
  name: string;
  color: string | null;
  createdAt: string;
};

export function tagList(): Promise<Tag[]> {
  return apiInvoke("tag_list");
}

export function tagUpsert(input: {
  id?: string;
  name: string;
  color?: string | null;
}): Promise<Tag> {
  return apiInvoke("tag_upsert", { input });
}

export function tagDelete(id: string): Promise<void> {
  return apiInvoke("tag_delete", { id });
}

export function conversationTagsGet(conversationId: string): Promise<Tag[]> {
  return apiInvoke("conversation_tags_get", { conversationId });
}

export function conversationTagsSet(
  conversationId: string,
  tagIds: string[],
): Promise<Tag[]> {
  return apiInvoke("conversation_tags_set", {
    input: { conversationId, tagIds },
  });
}
