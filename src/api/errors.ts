/** Structured errors from Rust `AppError` (camelCase JSON). */

export type AppErrorPayload = {
  code: string;
  message: string;
  retryable: boolean;
};

export const ErrorCodes = {
  VALIDATION: "VALIDATION",
  NOT_FOUND: "NOT_FOUND",
  IO: "IO",
  DB: "DB",
  NETWORK: "NETWORK",
  AUTH: "AUTH",
  VAULT: "VAULT",
  PARSE: "PARSE",
  CANCELLED: "CANCELLED",
  NO_PROVIDER: "NO_PROVIDER",
  INTERNAL: "INTERNAL",
} as const;

export type ErrorCode = (typeof ErrorCodes)[keyof typeof ErrorCodes];

export function isAppErrorPayload(value: unknown): value is AppErrorPayload {
  if (!value || typeof value !== "object") return false;
  const v = value as Record<string, unknown>;
  return (
    typeof v.code === "string" &&
    typeof v.message === "string" &&
    typeof v.retryable === "boolean"
  );
}

/** Tauri may wrap errors as object or JSON string. */
export function parseInvokeError(error: unknown): AppErrorPayload {
  if (isAppErrorPayload(error)) return error;

  if (typeof error === "string") {
    try {
      const parsed: unknown = JSON.parse(error);
      if (isAppErrorPayload(parsed)) return parsed;
    } catch {
      /* plain string */
    }
    return {
      code: ErrorCodes.INTERNAL,
      message: error,
      retryable: true,
    };
  }

  if (error instanceof Error) {
    return {
      code: ErrorCodes.INTERNAL,
      message: error.message,
      retryable: true,
    };
  }

  return {
    code: ErrorCodes.INTERNAL,
    message: String(error),
    retryable: true,
  };
}
