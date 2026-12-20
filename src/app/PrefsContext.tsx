import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { t, type Messages } from "../i18n";
import type { Locale, ThemeMode } from "../i18n/types";

const LOCALE_KEY = "xfai.locale";
const THEME_KEY = "xfai.theme";

type Prefs = {
  locale: Locale;
  theme: ThemeMode;
  messages: Messages;
  setLocale: (l: Locale) => void;
  setTheme: (t: ThemeMode) => void;
  toggleLocale: () => void;
};

const PrefsContext = createContext<Prefs | null>(null);

function readLocale(): Locale {
  const v = localStorage.getItem(LOCALE_KEY);
  return v === "en" ? "en" : "zh";
}

function readTheme(): ThemeMode {
  const v = localStorage.getItem(THEME_KEY);
  if (v === "light" || v === "dark" || v === "system") return v;
  return "system";
}

function applyTheme(mode: ThemeMode) {
  const dark =
    mode === "dark" ||
    (mode === "system" &&
      window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
}

export function PrefsProvider({ children }: { children: ReactNode }) {
  const [locale, setLocaleState] = useState<Locale>(readLocale);
  const [theme, setThemeState] = useState<ThemeMode>(readTheme);

  useEffect(() => {
    applyTheme(theme);
    localStorage.setItem(THEME_KEY, theme);
    if (theme !== "system") return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => applyTheme("system");
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [theme]);

  useEffect(() => {
    localStorage.setItem(LOCALE_KEY, locale);
    document.documentElement.lang = locale === "zh" ? "zh-CN" : "en";
  }, [locale]);

  const setLocale = useCallback((l: Locale) => setLocaleState(l), []);
  const setTheme = useCallback((m: ThemeMode) => setThemeState(m), []);
  const toggleLocale = useCallback(
    () => setLocaleState((prev) => (prev === "zh" ? "en" : "zh")),
    [],
  );

  const value = useMemo(
    () => ({
      locale,
      theme,
      messages: t(locale),
      setLocale,
      setTheme,
      toggleLocale,
    }),
    [locale, theme, setLocale, setTheme, toggleLocale],
  );

  return (
    <PrefsContext.Provider value={value}>{children}</PrefsContext.Provider>
  );
}

export function usePrefs(): Prefs {
  const ctx = useContext(PrefsContext);
  if (!ctx) throw new Error("usePrefs must be used within PrefsProvider");
  return ctx;
}
