import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";
import type {
  ChatChunkEvent,
  ChatDoneEvent,
  ChatErrorEvent,
  ChatTrimEvent,
} from "../api/chat";

type Handlers = {
  onChunk: (e: ChatChunkEvent) => void;
  onDone: (e: ChatDoneEvent) => void;
  onError: (e: ChatErrorEvent) => void;
  onTrim?: (e: ChatTrimEvent) => void;
};

/** Subscribe to chat://chunk|done|error|trim for the app lifetime of the hook. */
export function useChatStream(handlers: Handlers) {
  const ref = useRef(handlers);
  ref.current = handlers;

  useEffect(() => {
    const unlisteners: UnlistenFn[] = [];
    let cancelled = false;

    async function setup() {
      const u1 = await listen<ChatChunkEvent>("chat://chunk", (ev) => {
        ref.current.onChunk(ev.payload);
      });
      const u2 = await listen<ChatDoneEvent>("chat://done", (ev) => {
        ref.current.onDone(ev.payload);
      });
      const u3 = await listen<ChatErrorEvent>("chat://error", (ev) => {
        ref.current.onError(ev.payload);
      });
      const u4 = await listen<ChatTrimEvent>("chat://trim", (ev) => {
        ref.current.onTrim?.(ev.payload);
      });
      if (cancelled) {
        u1();
        u2();
        u3();
        u4();
        return;
      }
      unlisteners.push(u1, u2, u3, u4);
    }

    void setup();
    return () => {
      cancelled = true;
      for (const u of unlisteners) u();
    };
  }, []);
}
