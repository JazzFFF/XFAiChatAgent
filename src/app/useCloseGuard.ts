import { useEffect, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useInflight } from "./InflightContext";
import { usePrefs } from "./PrefsContext";

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** Intercept window close while generation is in flight (REQ-015). */
export function useCloseGuard() {
  const { inflightCount, stopAll } = useInflight();
  const { messages: m } = usePrefs();
  const inflightRef = useRef(inflightCount);
  const stopRef = useRef(stopAll);
  const msgRef = useRef(m.shell.closeConfirm);
  inflightRef.current = inflightCount;
  stopRef.current = stopAll;
  msgRef.current = m.shell.closeConfirm;

  useEffect(() => {
    if (!isTauri()) return;

    let unlisten: (() => void) | undefined;
    let cancelled = false;

    void (async () => {
      try {
        const win = getCurrentWindow();
        unlisten = await win.onCloseRequested(async (event) => {
          if (inflightRef.current <= 0) return;
          event.preventDefault();
          const ok = window.confirm(msgRef.current);
          if (!ok) return;
          await stopRef.current();
          await win.destroy();
        });
        if (cancelled) unlisten();
      } catch {
        /* not in Tauri / permission missing — ignore in web preview */
      }
    })();

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);
}
