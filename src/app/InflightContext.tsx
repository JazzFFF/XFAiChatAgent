import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { chatStop } from "../api/chat";

type InflightApi = {
  /** Number of assistant messages currently streaming. */
  inflightCount: number;
  begin: (msgId: string) => void;
  end: (msgId: string) => void;
  stopAll: () => Promise<void>;
};

const InflightContext = createContext<InflightApi | null>(null);

/** Tracks in-flight chat generations across route changes (REQ-015). */
export function InflightProvider({ children }: { children: ReactNode }) {
  const idsRef = useRef(new Set<string>());
  const [inflightCount, setInflightCount] = useState(0);

  const sync = useCallback(() => {
    setInflightCount(idsRef.current.size);
  }, []);

  const begin = useCallback(
    (msgId: string) => {
      idsRef.current.add(msgId);
      sync();
    },
    [sync],
  );

  const end = useCallback(
    (msgId: string) => {
      idsRef.current.delete(msgId);
      sync();
    },
    [sync],
  );

  const stopAll = useCallback(async () => {
    const ids = [...idsRef.current];
    await Promise.all(
      ids.map(async (id) => {
        try {
          await chatStop(id);
        } catch {
          /* ignore */
        }
        idsRef.current.delete(id);
      }),
    );
    sync();
  }, [sync]);

  const value = useMemo(
    () => ({ inflightCount, begin, end, stopAll }),
    [inflightCount, begin, end, stopAll],
  );

  return (
    <InflightContext.Provider value={value}>{children}</InflightContext.Provider>
  );
}

export function useInflight(): InflightApi {
  const ctx = useContext(InflightContext);
  if (!ctx) throw new Error("useInflight must be used within InflightProvider");
  return ctx;
}
