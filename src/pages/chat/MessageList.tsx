import { useEffect, useState } from "react";
import type { Message } from "../../api/chat";
import { messageSiblings } from "../../api/chat";
import { MarkdownView } from "../../components/MarkdownView";

type Props = {
  messages: Message[];
  streamingIds: Set<string>;
  onCopy: (msg: Message) => void;
  onEditResend: (msg: Message) => void;
  onDelete: (msg: Message) => void;
  onStop: (msgId: string) => void;
  onExport: (msg: Message) => void;
  onBranch: (msg: Message) => void;
  onSwitchSibling: (siblingId: string) => void;
  emptyHint: string;
  labels?: {
    branch: string;
    prev: string;
    next: string;
    speak?: string;
  };
};

function SiblingNav({
  msg,
  onSwitch,
  prevLabel,
  nextLabel,
}: {
  msg: Message;
  onSwitch: (id: string) => void;
  prevLabel: string;
  nextLabel: string;
}) {
  const [info, setInfo] = useState<{ index: number; total: number } | null>(
    null,
  );

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const s = await messageSiblings(msg.id);
        if (!cancelled && s.siblings.length > 1) {
          setInfo({ index: s.index, total: s.siblings.length });
        } else if (!cancelled) {
          setInfo(null);
        }
      } catch {
        if (!cancelled) setInfo(null);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [msg.id]);

  if (!info || info.total <= 1) return null;

  return (
    <span className="branch-nav" style={{ marginLeft: 8 }}>
      <button
        type="button"
        className="btn"
        style={{ padding: "0 6px", minWidth: 0 }}
        disabled={info.index <= 0}
        onClick={async () => {
          const s = await messageSiblings(msg.id);
          const prev = s.siblings[s.index - 1];
          if (prev) onSwitch(prev.id);
        }}
      >
        {prevLabel}
      </button>
      <span style={{ margin: "0 6px", fontSize: 12 }}>
        {info.index + 1}/{info.total}
      </span>
      <button
        type="button"
        className="btn"
        style={{ padding: "0 6px", minWidth: 0 }}
        disabled={info.index >= info.total - 1}
        onClick={async () => {
          const s = await messageSiblings(msg.id);
          const next = s.siblings[s.index + 1];
          if (next) onSwitch(next.id);
        }}
      >
        {nextLabel}
      </button>
    </span>
  );
}

export function MessageList({
  messages,
  streamingIds,
  onCopy,
  onEditResend,
  onDelete,
  onStop,
  onExport,
  onBranch,
  onSwitchSibling,
  emptyHint,
  labels,
}: Props) {
  const L = {
    branch: labels?.branch ?? "Branch…",
    prev: labels?.prev ?? "←",
    next: labels?.next ?? "→",
    speak: labels?.speak ?? "Speak",
  };

  function speak(text: string) {
    const t = text.trim();
    if (!t || typeof window === "undefined" || !window.speechSynthesis) return;
    window.speechSynthesis.cancel();
    const u = new SpeechSynthesisUtterance(t);
    window.speechSynthesis.speak(u);
  }

  if (messages.length === 0) {
    return (
      <div className="messages">
        <p className="empty-hint">{emptyHint}</p>
      </div>
    );
  }

  return (
    <div className="messages">
      {messages.map((msg) => {
        const streaming =
          msg.status === "streaming" || streamingIds.has(msg.id);
        const isUser = msg.role === "user";
        return (
          <div key={msg.id} className={isUser ? "msg user" : "msg assistant"}>
            <div className="role">
              {isUser ? "You" : "Assistant"}
              {streaming
                ? " · streaming"
                : msg.status !== "complete"
                  ? ` · ${msg.status}`
                  : ""}
              {!streaming ? (
                <SiblingNav
                  msg={msg}
                  onSwitch={onSwitchSibling}
                  prevLabel={L.prev}
                  nextLabel={L.next}
                />
              ) : null}
            </div>
            <div className="bubble">
              {isUser ? (
                <div className="plain">{msg.content}</div>
              ) : (
                <MarkdownView content={msg.content || (streaming ? "…" : "")} />
              )}
            </div>
            <div className="actions">
              <button type="button" onClick={() => onCopy(msg)}>
                Copy
              </button>
              {!streaming && msg.content.trim() ? (
                <button type="button" onClick={() => speak(msg.content)}>
                  {L.speak}
                </button>
              ) : null}
              {!streaming ? (
                <button type="button" onClick={() => onExport(msg)}>
                  Export
                </button>
              ) : null}
              {!streaming ? (
                <button type="button" onClick={() => onBranch(msg)}>
                  {L.branch}
                </button>
              ) : null}
              {isUser ? (
                <button type="button" onClick={() => onEditResend(msg)}>
                  Edit & resend
                </button>
              ) : null}
              {streaming ? (
                <button type="button" onClick={() => onStop(msg.id)}>
                  Stop
                </button>
              ) : (
                <button type="button" onClick={() => onDelete(msg)}>
                  Delete
                </button>
              )}
            </div>
          </div>
        );
      })}
    </div>
  );
}
