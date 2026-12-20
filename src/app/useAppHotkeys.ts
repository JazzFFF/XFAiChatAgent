import { useEffect, useRef } from "react";
import { useNavigate } from "react-router-dom";
import { useChatPinHandlers } from "./ChatPinContext";
import { usePrefs } from "./PrefsContext";

function isTypingTarget(t: EventTarget | null): boolean {
  if (!(t instanceof HTMLElement)) return false;
  const tag = t.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
  return t.isContentEditable;
}

/** Global hotkeys: Ctrl+N / Ctrl+K / Esc / Ctrl+Shift+L (REQ-014). */
export function useAppHotkeys() {
  const pin = useChatPinHandlers();
  const { toggleLocale } = usePrefs();
  const navigate = useNavigate();
  const pinRef = useRef(pin);
  pinRef.current = pin;

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      if (e.ctrlKey && e.shiftKey && (e.key === "L" || e.key === "l")) {
        e.preventDefault();
        toggleLocale();
        return;
      }

      if (e.key === "Escape") {
        if (pinRef.current?.canStop) {
          e.preventDefault();
          pinRef.current.stopAll();
        }
        return;
      }

      if (!e.ctrlKey || e.altKey || e.metaKey) return;

      const key = e.key.toLowerCase();
      if (key === "n") {
        if (isTypingTarget(e.target) && !(e.target instanceof HTMLInputElement && (e.target as HTMLInputElement).type === "search")) {
          // allow in plain text fields only skip if textarea composing long text — still prevent for N
        }
        e.preventDefault();
        navigate("/");
        window.setTimeout(() => pinRef.current?.newChat(), 30);
        return;
      }
      if (key === "k") {
        e.preventDefault();
        navigate("/");
        window.setTimeout(() => pinRef.current?.focusSearch(), 50);
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [navigate, toggleLocale]);
}
