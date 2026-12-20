import { apiInvoke } from "./client";

export type SttResult = {
  text: string;
  provider: string;
};

export function sttTranscribe(input: {
  audioBase64: string;
  mime?: string;
  filename?: string;
}): Promise<SttResult> {
  return apiInvoke("stt_transcribe", {
    input: {
      audioBase64: input.audioBase64,
      mime: input.mime ?? null,
      filename: input.filename ?? null,
    },
  });
}

/** Convert Blob to raw base64 (no data: prefix). */
export async function blobToBase64(blob: Blob): Promise<string> {
  const buf = await blob.arrayBuffer();
  const bytes = new Uint8Array(buf);
  let binary = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}
