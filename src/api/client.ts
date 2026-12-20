import { invoke } from "@tauri-apps/api/core";
import { parseInvokeError, type AppErrorPayload } from "./errors";

export class InvokeAppError extends Error {
  readonly payload: AppErrorPayload;

  constructor(payload: AppErrorPayload) {
    super(payload.message);
    this.name = "InvokeAppError";
    this.payload = payload;
  }
}

/** Single entry for all Tauri invokes — never call `invoke` from pages. */
export async function apiInvoke<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (error) {
    throw new InvokeAppError(parseInvokeError(error));
  }
}
