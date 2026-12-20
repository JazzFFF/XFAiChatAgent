import { apiInvoke } from "./client";

export type BackupResult = { path: string };

export function backupExportZip(path?: string): Promise<BackupResult> {
  return apiInvoke("backup_export_zip", {
    input: { path: path ?? null },
  });
}

export function backupRestoreZip(path?: string): Promise<BackupResult> {
  return apiInvoke("backup_restore_zip", {
    input: { path: path ?? null },
  });
}
