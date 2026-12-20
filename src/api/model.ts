import { apiInvoke } from "./client";

export type Model = {
  id: string;
  providerId: string;
  modelId: string;
  displayName: string | null;
  capsJson: string | null;
};

export function modelList(providerId?: string): Promise<Model[]> {
  return apiInvoke("model_list", {
    providerId: providerId ?? null,
  });
}

export function modelRefresh(providerId: string): Promise<Model[]> {
  return apiInvoke("model_refresh", { providerId });
}
