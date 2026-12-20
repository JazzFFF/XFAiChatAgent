import { apiInvoke } from "./client";

export type Prompt = {
  id: string;
  title: string;
  category: string | null;
  body: string;
  variables: string[];
  updatedAt: string;
  recommendedCharacterId?: string | null;
};

export type Character = {
  id: string;
  name: string;
  systemPrompt: string;
  updatedAt: string;
};

export function promptList(category?: string): Promise<Prompt[]> {
  return apiInvoke("prompt_list", { category: category ?? null });
}

export function promptCategories(): Promise<string[]> {
  return apiInvoke("prompt_categories");
}

export function promptUpsert(input: {
  id?: string;
  title: string;
  category?: string | null;
  body: string;
}): Promise<Prompt> {
  return apiInvoke("prompt_upsert", { input });
}

export function promptDelete(id: string): Promise<void> {
  return apiInvoke("prompt_delete", { id });
}

export function promptDeleteCategory(category: string): Promise<number> {
  return apiInvoke("prompt_delete_category", { category });
}

export function promptRender(
  id: string,
  values: Record<string, string>,
): Promise<{ body: string; variables: string[] }> {
  return apiInvoke("prompt_render", { input: { id, values } });
}

export function characterList(): Promise<Character[]> {
  return apiInvoke("character_list");
}

export function characterUpsert(input: {
  id?: string;
  name: string;
  systemPrompt: string;
}): Promise<Character> {
  return apiInvoke("character_upsert", { input });
}

export function characterDelete(id: string): Promise<void> {
  return apiInvoke("character_delete", { id });
}

export function conversationApplyCharacter(
  conversationId: string,
  characterId: string | null,
): Promise<void> {
  return apiInvoke("conversation_apply_character", {
    input: { conversationId, characterId },
  });
}
