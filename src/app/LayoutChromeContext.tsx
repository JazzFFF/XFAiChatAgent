import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useState,
  type ReactNode,
} from "react";

const NAV_KEY = "xfai.ui.navCollapsed";
const LIST_KEY = "xfai.ui.listCollapsed";
const INSP_KEY = "xfai.ui.inspectorCollapsed";

function readBool(key: string, fallback = false): boolean {
  try {
    const v = localStorage.getItem(key);
    if (v === "1" || v === "true") return true;
    if (v === "0" || v === "false") return false;
  } catch {
    /* ignore */
  }
  return fallback;
}

type LayoutChrome = {
  navCollapsed: boolean;
  listCollapsed: boolean;
  inspectorCollapsed: boolean;
  setNavCollapsed: (v: boolean) => void;
  setListCollapsed: (v: boolean) => void;
  setInspectorCollapsed: (v: boolean) => void;
  toggleNav: () => void;
  toggleList: () => void;
  toggleInspector: () => void;
  /** Collapse list + inspector (+ optionally nav) for focus chat. */
  enterFocusChat: () => void;
  exitFocusChat: () => void;
  focusChat: boolean;
};

const Ctx = createContext<LayoutChrome | null>(null);

export function LayoutChromeProvider({ children }: { children: ReactNode }) {
  const [navCollapsed, setNavCollapsedState] = useState(() =>
    readBool(NAV_KEY, false),
  );
  const [listCollapsed, setListCollapsedState] = useState(() =>
    readBool(LIST_KEY, false),
  );
  const [inspectorCollapsed, setInspectorCollapsedState] = useState(() =>
    readBool(INSP_KEY, false),
  );

  const setNavCollapsed = useCallback((v: boolean) => {
    setNavCollapsedState(v);
    localStorage.setItem(NAV_KEY, v ? "1" : "0");
  }, []);
  const setListCollapsed = useCallback((v: boolean) => {
    setListCollapsedState(v);
    localStorage.setItem(LIST_KEY, v ? "1" : "0");
  }, []);
  const setInspectorCollapsed = useCallback((v: boolean) => {
    setInspectorCollapsedState(v);
    localStorage.setItem(INSP_KEY, v ? "1" : "0");
  }, []);

  const toggleNav = useCallback(
    () => setNavCollapsed(!navCollapsed),
    [navCollapsed, setNavCollapsed],
  );
  const toggleList = useCallback(
    () => setListCollapsed(!listCollapsed),
    [listCollapsed, setListCollapsed],
  );
  const toggleInspector = useCallback(
    () => setInspectorCollapsed(!inspectorCollapsed),
    [inspectorCollapsed, setInspectorCollapsed],
  );

  const enterFocusChat = useCallback(() => {
    setNavCollapsed(true);
    setListCollapsed(true);
    setInspectorCollapsed(true);
  }, [setNavCollapsed, setListCollapsed, setInspectorCollapsed]);

  const exitFocusChat = useCallback(() => {
    setNavCollapsed(false);
    setListCollapsed(false);
    setInspectorCollapsed(false);
  }, [setNavCollapsed, setListCollapsed, setInspectorCollapsed]);

  const focusChat = navCollapsed && listCollapsed && inspectorCollapsed;

  const value = useMemo(
    () => ({
      navCollapsed,
      listCollapsed,
      inspectorCollapsed,
      setNavCollapsed,
      setListCollapsed,
      setInspectorCollapsed,
      toggleNav,
      toggleList,
      toggleInspector,
      enterFocusChat,
      exitFocusChat,
      focusChat,
    }),
    [
      navCollapsed,
      listCollapsed,
      inspectorCollapsed,
      setNavCollapsed,
      setListCollapsed,
      setInspectorCollapsed,
      toggleNav,
      toggleList,
      toggleInspector,
      enterFocusChat,
      exitFocusChat,
      focusChat,
    ],
  );

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useLayoutChrome(): LayoutChrome {
  const v = useContext(Ctx);
  if (!v) throw new Error("useLayoutChrome outside LayoutChromeProvider");
  return v;
}
