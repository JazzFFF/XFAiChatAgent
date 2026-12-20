import { apiInvoke } from "./client";

export type Provider = {
  id: string;
  name: string;
  kind: string;
  baseUrl: string;
  timeoutSecs: number;
  hasKey: boolean;
  keyHint: string | null;
  createdAt: string;
  updatedAt: string;
};

export type ProviderUpsert = {
  id?: string;
  name: string;
  kind: string;
  baseUrl: string;
  timeoutSecs?: number;
};

export function providerList(): Promise<Provider[]> {
  return apiInvoke("provider_list");
}

export function providerUpsert(input: ProviderUpsert): Promise<Provider> {
  return apiInvoke("provider_upsert", { input });
}

export function providerDelete(id: string): Promise<void> {
  return apiInvoke("provider_delete", { id });
}

export function providerSetKey(id: string, key: string): Promise<{ hint: string }> {
  return apiInvoke("provider_set_key", { input: { id, key } });
}

export function providerClearKey(id: string): Promise<void> {
  return apiInvoke("provider_clear_key", { id });
}

export type ProviderTestResult = {
  ok: boolean;
  latencyMs: number;
};

export function providerTest(id: string): Promise<ProviderTestResult> {
  return apiInvoke("provider_test", { id });
}
