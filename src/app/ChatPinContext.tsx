import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useState,
  type ReactNode,
} from "react";

export type ChatPinHandlers = {
  newChat: () => void;
  stopAll: () => void;
  exportMd: () => void;
  importConv: () => void;
  focusSearch: () => void;
  canExport: boolean;
  canStop: boolean;
};

type Ctx = {
  handlers: ChatPinHandlers | null;
  setHandlers: (h: ChatPinHandlers | null) => void;
};

const ChatPinContext = createContext<Ctx | null>(null);

export function ChatPinProvider({ children }: { children: ReactNode }) {
  const [handlers, setHandlersState] = useState<ChatPinHandlers | null>(null);
  const setHandlers = useCallback((h: ChatPinHandlers | null) => {
    setHandlersState(h);
  }, []);

  const value = useMemo(
    () => ({ handlers, setHandlers }),
    [handlers, setHandlers],
  );

  return (
    <ChatPinContext.Provider value={value}>{children}</ChatPinContext.Provider>
  );
}

export function useChatPinRegister() {
  const ctx = useContext(ChatPinContext);
  return ctx?.setHandlers ?? ((_h: ChatPinHandlers | null) => {});
}

export function useChatPinHandlers(): ChatPinHandlers | null {
  return useContext(ChatPinContext)?.handlers ?? null;
}
