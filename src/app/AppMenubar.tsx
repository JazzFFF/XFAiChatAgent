import { useEffect, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";
import { usePrefs } from "./PrefsContext";
import { useChatPinHandlers } from "./ChatPinContext";
import type { ThemeMode } from "../i18n/types";

type MenuId = "file" | "edit" | "chat" | "model" | "plugin" | "view" | "help" | null;

type Entry = { label: string; action?: () => void; disabled?: boolean; sep?: boolean };

export function AppMenubar() {
  const { messages: m, theme, setTheme, toggleLocale } = usePrefs();
  const pin = useChatPinHandlers();
  const navigate = useNavigate();
  const [open, setOpen] = useState<MenuId>(null);
  const barRef = useRef<HTMLElement>(null);

  useEffect(() => {
    function onDoc(e: MouseEvent) {
      if (!barRef.current?.contains(e.target as Node)) setOpen(null);
    }
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, []);

  function cycleTheme() {
    const order: ThemeMode[] = ["system", "light", "dark"];
    const i = order.indexOf(theme);
    setTheme(order[(i + 1) % order.length]);
  }

  function renderMenu(id: NonNullable<MenuId>, label: string, entries: Entry[]) {
    return (
      <div className={open === id ? "menu-item open" : "menu-item"}>
        <button
          type="button"
          className="menu-trigger"
          onClick={() => setOpen((o) => (o === id ? null : id))}
        >
          {label}
        </button>
        <div className="menu-dropdown">
          {entries.map((e, idx) =>
            e.sep ? (
              <div key={`sep-${idx}`} className="sep" />
            ) : (
              <button
                key={e.label}
                type="button"
                disabled={e.disabled}
                onClick={() => {
                  setOpen(null);
                  e.action?.();
                }}
              >
                {e.label}
              </button>
            ),
          )}
        </div>
      </div>
    );
  }

  return (
    <header className="menubar" ref={barRef}>
      <div className="brand">
        <span className="brand-mark" aria-hidden />
        {m.brand}
      </div>
      {renderMenu("file", m.menu.file, [
        {
          label: m.shell.menuImport,
          action: () => {
            navigate("/");
            window.setTimeout(() => pin?.importConv(), 30);
          },
          disabled: !pin,
        },
        {
          label: m.shell.menuExportMd,
          action: () => pin?.exportMd(),
          disabled: !pin?.canExport,
        },
        { label: "", sep: true },
        {
          label: m.shell.menuSettings,
          action: () => navigate("/settings"),
        },
      ])}
      {renderMenu("edit", m.menu.edit, [
        {
          label: m.pin.newChat,
          action: () => {
            navigate("/");
            window.setTimeout(() => pin?.newChat(), 30);
          },
          disabled: !pin,
        },
        {
          label: m.pin.stop,
          action: () => pin?.stopAll(),
          disabled: !pin?.canStop,
        },
      ])}
      {renderMenu("chat", m.menu.chat, [
        { label: m.nav.allChats, action: () => navigate("/") },
        {
          label: m.shell.menuSearchChats,
          action: () => {
            navigate("/");
            window.setTimeout(() => pin?.focusSearch(), 50);
          },
          disabled: !pin,
        },
      ])}
      {renderMenu("model", m.menu.model, [
        { label: m.nav.models, action: () => navigate("/models") },
      ])}
      {renderMenu("plugin", m.menu.plugin, [
        {
          label: `${m.nav.plugins} (${m.nav.later})`,
          disabled: true,
        },
      ])}
      {renderMenu("view", m.menu.view, [
        { label: m.shell.menuCycleTheme, action: cycleTheme },
        { label: m.pin.lang, action: toggleLocale },
      ])}
      {renderMenu("help", m.menu.help, [
        {
          label: m.pages.about,
          action: () => navigate("/settings#about"),
        },
      ])}
      <div className="menubar-right">portable · v0.1.0</div>
    </header>
  );
}
