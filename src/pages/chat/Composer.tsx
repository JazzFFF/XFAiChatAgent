import { useEffect, useMemo, useRef, useState } from "react";
import type { Character } from "../../api/prompt";
import type { Prompt } from "../../api/prompt";
import type { Attachment } from "../../api/attachment";
import { blobToBase64, sttTranscribe } from "../../api/stt";
import { InvokeAppError } from "../../api/client";
import { usePrefs } from "../../app/PrefsContext";
import { SearchablePicker } from "../../components/SearchablePicker";

type Props = {
  draft: string;
  onDraftChange: (v: string) => void;
  onSend: () => void;
  onStopAll: () => void;
  canStop: boolean;
  disabled: boolean;
  prompts: Prompt[];
  insertPromptId: string;
  onInsertPromptId: (id: string) => void;
  onInsertPrompt: () => void;
  characters: Character[];
  characterId: string;
  onCharacterId: (id: string) => void;
  onApplyCharacter: () => void;
  pendingAttachments: Attachment[];
  onAttach: () => void;
  onRemoveAttachment: (id: string) => void;
  attachLabel?: string;
  withSearch: boolean;
  onWithSearch: (v: boolean) => void;
  searchLabel?: string;
  rigorousHint?: string | null;
  voiceLabels?: {
    start: string;
    stop: string;
    working: string;
  };
  onVoiceError?: (msg: string) => void;
  promptPickLabel?: string;
  promptInsertLabel?: string;
  characterPickLabel?: string;
  characterApplyLabel?: string;
  sendLabel?: string;
  stopLabel?: string;
};

type VoiceState = "idle" | "recording" | "working";

export function Composer({
  draft,
  onDraftChange,
  onSend,
  onStopAll,
  canStop,
  disabled,
  prompts,
  insertPromptId,
  onInsertPromptId,
  onInsertPrompt,
  characters,
  characterId,
  onCharacterId,
  onApplyCharacter,
  pendingAttachments,
  onAttach,
  onRemoveAttachment,
  attachLabel = "Attach",
  withSearch,
  onWithSearch,
  searchLabel = "Search",
  rigorousHint,
  voiceLabels,
  onVoiceError,
  promptPickLabel,
  promptInsertLabel,
  characterPickLabel,
  characterApplyLabel,
  sendLabel,
  stopLabel,
}: Props) {
  const { messages: m } = usePrefs();
  const labels = {
    promptPick: promptPickLabel ?? m.pages.promptPick,
    promptInsert: promptInsertLabel ?? m.pages.promptInsert,
    characterPick: characterPickLabel ?? m.pages.characterPick,
    characterApply: characterApplyLabel ?? m.pages.characterApply,
    send: sendLabel ?? m.pages.sendBtn,
    stop: stopLabel ?? m.pages.stopBtn,
  };
  const L = {
    start: voiceLabels?.start ?? "Mic",
    stop: voiceLabels?.stop ?? "Stop mic",
    working: voiceLabels?.working ?? "Transcribing…",
  };
  const [voice, setVoice] = useState<VoiceState>("idle");
  const mediaRef = useRef<MediaRecorder | null>(null);
  const chunksRef = useRef<BlobPart[]>([]);
  const streamRef = useRef<MediaStream | null>(null);

  const charNameById = useMemo(() => {
    const map = new Map<string, string>();
    for (const c of characters) map.set(c.id, c.name);
    return map;
  }, [characters]);

  const promptItems = useMemo(
    () =>
      prompts.map((p) => {
        const recId = p.recommendedCharacterId ?? null;
        const recName = recId ? charNameById.get(recId) : undefined;
        return {
          id: p.id,
          label: p.category ? `${p.title}（${p.category}）` : p.title,
          hint: recName
            ? `${m.pages.promptRecommendedRole}：${recName}`
            : undefined,
          searchText: `${p.title} ${p.category ?? ""} ${recName ?? ""}`,
        };
      }),
    [prompts, charNameById, m.pages.promptRecommendedRole],
  );

  const characterItems = useMemo(
    () =>
      characters.map((c) => ({
        id: c.id,
        label: c.name,
        searchText: c.name,
      })),
    [characters],
  );

  const selectedPrompt = prompts.find((p) => p.id === insertPromptId);
  const recommendedId = selectedPrompt?.recommendedCharacterId ?? null;
  const recommendedName = recommendedId
    ? charNameById.get(recommendedId)
    : undefined;

  useEffect(() => {
    return () => {
      mediaRef.current?.stop();
      streamRef.current?.getTracks().forEach((t) => t.stop());
    };
  }, []);

  function onPickPrompt(id: string) {
    onInsertPromptId(id);
    if (!id) return;
    const p = prompts.find((x) => x.id === id);
    const rec = p?.recommendedCharacterId;
    if (rec && characters.some((c) => c.id === rec)) {
      onCharacterId(rec);
    }
  }

  async function toggleVoice() {
    if (disabled || voice === "working") return;

    if (voice === "recording") {
      mediaRef.current?.stop();
      return;
    }

    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      streamRef.current = stream;
      const mime = MediaRecorder.isTypeSupported("audio/webm;codecs=opus")
        ? "audio/webm;codecs=opus"
        : MediaRecorder.isTypeSupported("audio/webm")
          ? "audio/webm"
          : "";
      const rec = mime
        ? new MediaRecorder(stream, { mimeType: mime })
        : new MediaRecorder(stream);
      chunksRef.current = [];
      rec.ondataavailable = (e) => {
        if (e.data.size > 0) chunksRef.current.push(e.data);
      };
      rec.onstop = () => {
        stream.getTracks().forEach((t) => t.stop());
        streamRef.current = null;
        mediaRef.current = null;
        void (async () => {
          setVoice("working");
          try {
            const blob = new Blob(chunksRef.current, {
              type: rec.mimeType || "audio/webm",
            });
            chunksRef.current = [];
            if (blob.size < 200) {
              onVoiceError?.("Recording too short");
              setVoice("idle");
              return;
            }
            const b64 = await blobToBase64(blob);
            const r = await sttTranscribe({
              audioBase64: b64,
              mime: blob.type || "audio/webm",
              filename: "voice.webm",
            });
            const next = draft.trim() ? `${draft.trim()} ${r.text}` : r.text;
            onDraftChange(next);
          } catch (e) {
            const msg =
              e instanceof InvokeAppError
                ? e.payload.message
                : e instanceof Error
                  ? e.message
                  : String(e);
            onVoiceError?.(msg);
          } finally {
            setVoice("idle");
          }
        })();
      };
      mediaRef.current = rec;
      rec.start();
      setVoice("recording");
    } catch (e) {
      onVoiceError?.(
        e instanceof Error ? e.message : "Microphone permission denied",
      );
      setVoice("idle");
    }
  }

  const voiceLabel =
    voice === "recording" ? L.stop : voice === "working" ? L.working : L.start;

  return (
    <div className="composer">
      <div className="composer-box">
        {pendingAttachments.length > 0 ? (
          <div
            className="attach-chips"
            style={{ display: "flex", flexWrap: "wrap", gap: 6, marginBottom: 8 }}
          >
            {pendingAttachments.map((a) => (
              <span
                key={a.id}
                className="chip"
                style={{ display: "inline-flex", alignItems: "center", gap: 4 }}
              >
                {a.fileName}
                <button
                  type="button"
                  className="btn"
                  style={{ padding: "0 4px", minWidth: 0 }}
                  onClick={() => onRemoveAttachment(a.id)}
                >
                  ×
                </button>
              </span>
            ))}
          </div>
        ) : null}
        <textarea
          placeholder="Message… (Enter to send, Shift+Enter newline)"
          value={draft}
          disabled={disabled}
          onChange={(e) => onDraftChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              onSend();
            }
          }}
          rows={3}
        />
        <div className="composer-bar">
          <button
            type="button"
            className="btn ghost"
            disabled={disabled}
            onClick={onAttach}
          >
            {attachLabel}
          </button>
          <button
            type="button"
            className={`btn ghost${voice === "recording" ? " primary" : ""}`}
            disabled={disabled || voice === "working"}
            onClick={() => void toggleVoice()}
            title={voiceLabel}
          >
            {voiceLabel}
          </button>
          <label
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: 4,
              fontSize: 13,
              opacity: disabled ? 0.5 : 1,
            }}
          >
            <input
              type="checkbox"
              checked={withSearch}
              disabled={disabled}
              onChange={(e) => onWithSearch(e.target.checked)}
            />
            {searchLabel}
          </label>
          <SearchablePicker
            items={promptItems}
            value={insertPromptId}
            onChange={onPickPrompt}
            placeholder={labels.promptPick}
            searchPlaceholder={m.pages.promptSearchPlaceholder}
            emptyLabel={m.pages.pickerNoMatch}
            disabled={disabled}
            aria-label={labels.promptPick}
            className="composer-picker"
          />
          <button type="button" className="btn ghost" onClick={onInsertPrompt}>
            {labels.promptInsert}
          </button>
          <SearchablePicker
            items={characterItems}
            value={characterId}
            onChange={onCharacterId}
            placeholder={labels.characterPick}
            searchPlaceholder={m.pages.characterSearchPlaceholder}
            emptyLabel={m.pages.pickerNoMatch}
            disabled={disabled}
            aria-label={labels.characterPick}
            className="composer-picker"
          />
          <button type="button" className="btn ghost" onClick={onApplyCharacter}>
            {labels.characterApply}
          </button>
          <span className="composer-spacer" />
          {canStop ? (
            <button type="button" className="btn" onClick={onStopAll}>
              {labels.stop}
            </button>
          ) : null}
          <button
            type="button"
            className="btn primary"
            onClick={onSend}
            disabled={disabled || !draft.trim()}
          >
            {labels.send}
          </button>
        </div>
        {recommendedName ? (
          <p className="hint composer-rec-hint">
            {m.pages.promptRecommendedHint.replace("{role}", recommendedName)}
          </p>
        ) : null}
        {rigorousHint ? (
          <p className="hint" style={{ margin: "6px 0 0", fontSize: 12 }}>
            {rigorousHint}
          </p>
        ) : null}
      </div>
    </div>
  );
}
