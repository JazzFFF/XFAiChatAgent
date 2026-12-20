import type { Messages } from "../i18n";
import { ErrorCodes, type AppErrorPayload } from "./errors";

/** Map stable error codes to localized user-facing copy (REQ-016). */
export function localizeAppError(
  err: AppErrorPayload,
  messages: Messages,
): { title: string; detail: string; retryable: boolean } {
  const map = messages.errors;
  const title = map.codes[err.code as keyof typeof map.codes] ?? map.codes.INTERNAL;
  return {
    title,
    detail: err.message || map.fallbackDetail,
    retryable: err.retryable,
  };
}

export function errorCodeList(): string[] {
  return Object.values(ErrorCodes);
}
