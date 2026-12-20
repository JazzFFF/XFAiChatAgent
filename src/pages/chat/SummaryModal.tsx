import { useEffect, useState } from "react";

type Props = {
  open: boolean;
  onClose: () => void;
  instruction: string;
  onInstructionChange: (v: string) => void;
  summary: string | null;
  summarizing: boolean;
  onSummarize: () => void;
  disabled: boolean;
  labels: {
    title: string;
    instructionLabel: string;
    instructionPlaceholder: string;
    instructionHint: string;
    summarize: string;
    summarizing: string;
    empty: string;
    copy: string;
    copied: string;
    close: string;
  };
};

export function SummaryModal({
  open,
  onClose,
  instruction,
  onInstructionChange,
  summary,
  summarizing,
  onSummarize,
  disabled,
  labels,
}: Props) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!open) setCopied(false);
  }, [open]);

  if (!open) return null;

  async function onCopy() {
    const text = summary?.trim();
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    } catch {
      /* ignore */
    }
  }

  return (
    <div
      className="modal-backdrop"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget && !summarizing) onClose();
      }}
    >
      <div
        className="modal modal-summary"
        role="dialog"
        aria-modal="true"
        aria-labelledby="summary-modal-title"
      >
        <h2 id="summary-modal-title">{labels.title}</h2>

        <div className="field">
          <label htmlFor="summary-instruction">{labels.instructionLabel}</label>
          <textarea
            id="summary-instruction"
            rows={3}
            value={instruction}
            disabled={disabled || summarizing}
            placeholder={labels.instructionPlaceholder}
            onChange={(e) => onInstructionChange(e.target.value)}
          />
          <p className="hint" style={{ margin: "6px 0 0", fontSize: 12 }}>
            {labels.instructionHint}
          </p>
        </div>

        <div className="modal-actions" style={{ justifyContent: "flex-start" }}>
          <button
            type="button"
            className="btn primary"
            disabled={disabled || summarizing}
            onClick={onSummarize}
          >
            {summarizing ? labels.summarizing : labels.summarize}
          </button>
          <button
            type="button"
            className="btn"
            disabled={!summary?.trim()}
            onClick={() => void onCopy()}
          >
            {copied ? labels.copied : labels.copy}
          </button>
          <span style={{ flex: 1 }} />
          <button
            type="button"
            className="btn"
            disabled={summarizing}
            onClick={onClose}
          >
            {labels.close}
          </button>
        </div>

        <div className="summary-result">
          {summary?.trim() ? summary : labels.empty}
        </div>
      </div>
    </div>
  );
}
