import { apiInvoke } from "./client";

export type Plugin = {
  id: string;
  name: string;
  enabled: boolean;
  kind: string;
  configJson?: string | null;
  source: string;
  createdAt: string;
};

export function pluginList(): Promise<Plugin[]> {
  return apiInvoke("plugin_list");
}

export function pluginSetEnabled(id: string, enabled: boolean): Promise<Plugin> {
  return apiInvoke("plugin_set_enabled", { input: { id, enabled } });
}

export function pluginImportJson(json: unknown): Promise<Plugin> {
  return apiInvoke("plugin_import_json", { input: { json } });
}

export function pluginDelete(id: string): Promise<void> {
  return apiInvoke("plugin_delete", { input: { id } });
}

export type ConversationPluginRow = {
  id: string;
  name: string;
  kind: string;
  source: string;
  globalEnabled: boolean;
  overrideEnabled: boolean | null;
  effective: boolean;
};

export function conversationPluginsGet(
  conversationId: string,
): Promise<ConversationPluginRow[]> {
  return apiInvoke("conversation_plugins_get", {
    input: { conversationId },
  });
}

export function conversationPluginsSet(
  conversationId: string,
  items: { pluginId: string; enabled: boolean | null }[],
): Promise<ConversationPluginRow[]> {
  return apiInvoke("conversation_plugins_set", {
    input: { conversationId, items },
  });
}

export type AppLockStatus = {
  enabled: boolean;
};

export function appLockStatus(): Promise<AppLockStatus> {
  return apiInvoke("app_lock_status");
}

export function appLockSetPassword(password: string): Promise<void> {
  return apiInvoke("app_lock_set_password", { input: { password } });
}

export function appLockVerify(password: string): Promise<boolean> {
  return apiInvoke("app_lock_verify", { input: { password } });
}

export function appLockClear(password: string): Promise<void> {
  return apiInvoke("app_lock_clear", { input: { password } });
}

export type LocalApiStatus = {
  enabled: boolean;
  listening: boolean;
  port?: number | null;
  bind: string;
  listenAddr?: string | null;
  tokenSet: boolean;
};

export function localApiStatus(): Promise<LocalApiStatus> {
  return apiInvoke("local_api_status");
}

export function localApiSetEnabled(
  enabled: boolean,
  port?: number,
  bind?: string,
): Promise<LocalApiStatus> {
  return apiInvoke("local_api_set_enabled", {
    input: { enabled, port: port ?? null, bind: bind ?? null },
  });
}

export function localApiRegenerateToken(): Promise<LocalApiStatus> {
  return apiInvoke("local_api_regenerate_token");
}
