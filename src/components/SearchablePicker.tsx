import { useEffect, useId, useMemo, useRef, useState } from "react";

export type SearchablePickerItem = {
  id: string;
  /** Primary label in the closed button / list. */
  label: string;
  /** Optional secondary line (e.g. recommended role). */
  hint?: string;
  /** Extra text included in search (category, tags…). */
  searchText?: string;
};

type Props = {
  items: SearchablePickerItem[];
  value: string;
  onChange: (id: string) => void;
  placeholder: string;
  searchPlaceholder: string;
  emptyLabel: string;
  disabled?: boolean;
  "aria-label"?: string;
  className?: string;
};

export function SearchablePicker({
  items,
  value,
  onChange,
  placeholder,
  searchPlaceholder,
  emptyLabel,
  disabled,
  "aria-label": ariaLabel,
  className,
}: Props) {
  const listId = useId();
  const rootRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const [open, setOpen] = useState(false);
  const [q, setQ] = useState("");

  const selected = items.find((i) => i.id === value);

  const filtered = useMemo(() => {
    const needle = q.trim().toLowerCase();
    if (!needle) return items;
    return items.filter((i) => {
      const hay = `${i.label} ${i.hint ?? ""} ${i.searchText ?? ""}`.toLowerCase();
      return hay.includes(needle);
    });
  }, [items, q]);

  useEffect(() => {
    if (!open) return;
    function onDoc(e: MouseEvent) {
      if (!rootRef.current?.contains(e.target as Node)) {
        setOpen(false);
        setQ("");
      }
    }
    function onKey(e: KeyboardEvent) {
      if (e.key === "Escape") {
        setOpen(false);
        setQ("");
      }
    }
    document.addEventListener("mousedown", onDoc);
    window.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDoc);
      window.removeEventListener("keydown", onKey);
    };
  }, [open]);

  useEffect(() => {
    if (open) {
      queueMicrotask(() => inputRef.current?.focus());
    }
  }, [open]);

  function pick(id: string) {
    onChange(id);
    setOpen(false);
    setQ("");
  }

  return (
    <div
      className={`searchable-picker${className ? ` ${className}` : ""}${open ? " open" : ""}`}
      ref={rootRef}
    >
      <button
        type="button"
        className="searchable-picker-trigger"
        disabled={disabled}
        aria-label={ariaLabel ?? placeholder}
        aria-expanded={open}
        aria-controls={listId}
        onClick={() => {
          if (disabled) return;
          setOpen((v) => !v);
        }}
      >
        <span className="searchable-picker-trigger-text">
          {selected ? selected.label : placeholder}
        </span>
        <span className="searchable-picker-caret" aria-hidden>
          ▾
        </span>
      </button>
      {open ? (
        <div className="searchable-picker-panel" id={listId} role="listbox">
          <input
            ref={inputRef}
            type="search"
            className="searchable-picker-search"
            placeholder={searchPlaceholder}
            value={q}
            onChange={(e) => setQ(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && filtered.length === 1) {
                e.preventDefault();
                pick(filtered[0].id);
              }
            }}
          />
          <div className="searchable-picker-list">
            <button
              type="button"
              role="option"
              className={`searchable-picker-option${!value ? " active" : ""}`}
              aria-selected={!value}
              onClick={() => pick("")}
            >
              {placeholder}
            </button>
            {filtered.length === 0 ? (
              <div className="searchable-picker-empty">{emptyLabel}</div>
            ) : (
              filtered.map((item) => (
                <button
                  key={item.id}
                  type="button"
                  role="option"
                  className={`searchable-picker-option${value === item.id ? " active" : ""}`}
                  aria-selected={value === item.id}
                  onClick={() => pick(item.id)}
                >
                  <span className="searchable-picker-option-label">{item.label}</span>
                  {item.hint ? (
                    <span className="searchable-picker-option-hint">{item.hint}</span>
                  ) : null}
                </button>
              ))
            )}
          </div>
        </div>
      ) : null}
    </div>
  );
}
