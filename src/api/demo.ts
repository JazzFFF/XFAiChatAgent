import { apiInvoke } from "./client";

export function greet(name: string): Promise<string> {
  return apiInvoke<string>("greet", { name });
}

/** Dev helper: trigger a structured AppError from Rust. */
export function errorSample(code?: string): Promise<void> {
  return apiInvoke<void>("error_sample", { code });
}
