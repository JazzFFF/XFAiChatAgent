import { useEffect, useRef, useState } from "react";

type Props = {
  disabled?: boolean;
  onExportMd: () => void;
  onExportJson: () => void;
  onExportPdf: () => void;
  labels?: {
    trigger: string;
    md: string;
    json: string;
    pdf: string;
  };
};

/** Conversation export dropdown (MD / JSON / print-HTML for PDF). */
export function ExportMenu({
  disabled,
  onExportMd,
  onExportJson,
  onExportPdf,
  labels,
}: Props) {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const L = {
    trigger: labels?.trigger ?? "Export ▾",
    md: labels?.md ?? "Conversation as Markdown…",
    json: labels?.json ?? "Conversation as JSON…",
    pdf: labels?.pdf ?? "Printable HTML (PDF)…",
  };

  useEffect(() => {
    if (!open) return;
    function onDoc(e: MouseEvent) {
      if (!root.current?.contains(e.target as Node)) setOpen(false);
    }
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, [open]);

  return (
    <div className="select-demo export-menu" ref={root}>
      <button
        type="button"
        className="btn trigger"
        disabled={disabled}
        onClick={() => setOpen((o) => !o)}
      >
        {L.trigger}
      </button>
      {open ? (
        <div className="select-panel">
          <button
            type="button"
            className="opt"
            onClick={() => {
              setOpen(false);
              onExportMd();
            }}
          >
            {L.md}
          </button>
          <button
            type="button"
            className="opt"
            onClick={() => {
              setOpen(false);
              onExportJson();
            }}
          >
            {L.json}
          </button>
          <button
            type="button"
            className="opt"
            onClick={() => {
              setOpen(false);
              onExportPdf();
            }}
          >
            {L.pdf}
          </button>
        </div>
      ) : null}
    </div>
  );
}
