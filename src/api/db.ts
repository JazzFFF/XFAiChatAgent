import { apiInvoke } from "./client";

export type DbHealth = {
  ok: boolean;
  path: string;
  schemaVersion: number;
  providerCount: number;
};

export function dbHealth(): Promise<DbHealth> {
  return apiInvoke<DbHealth>("db_health");
}
