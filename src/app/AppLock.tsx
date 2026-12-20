import { useEffect, useState, type FormEvent, type ReactNode } from "react";
import { appLockStatus, appLockVerify } from "../api/plugin";
import { InvokeAppError } from "../api/client";
import { localizeAppError } from "../api/localizeError";
import { usePrefs } from "./PrefsContext";

type Props = {
  children: ReactNode;
};

/** Session gate: if app lock is enabled, require password once per launch. */
export function AppLock({ children }: Props) {
  const { messages: m } = usePrefs();
  const [checking, setChecking] = useState(true);
  const [locked, setLocked] = useState(false);
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const s = await appLockStatus();
        if (!cancelled) {
          setLocked(s.enabled);
          setChecking(false);
        }
      } catch {
        if (!cancelled) {
          setLocked(false);
          setChecking(false);
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  async function onUnlock(e: FormEvent) {
    e.preventDefault();
    setBusy(true);
    setError("");
    try {
      const ok = await appLockVerify(password);
      if (ok) {
        setLocked(false);
        setPassword("");
      } else {
        setError(m.pages.lockWrong);
      }
    } catch (err) {
      if (err instanceof InvokeAppError) {
        setError(localizeAppError(err.payload, m).detail);
      } else {
        setError(String(err));
      }
    } finally {
      setBusy(false);
    }
  }

  if (checking) {
    return (
      <div className="app-lock">
        <p className="settings-meta">{m.pages.loading}</p>
      </div>
    );
  }

  if (!locked) {
    return <>{children}</>;
  }

  return (
    <div className="app-lock">
      <form className="app-lock-card" onSubmit={(e) => void onUnlock(e)}>
        <h1>{m.pages.lockTitle}</h1>
        <p className="sub">{m.pages.lockSub}</p>
        <div className="field">
          <label htmlFor="app-lock-pw">{m.pages.lockPassword}</label>
          <input
            id="app-lock-pw"
            type="password"
            autoFocus
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="current-password"
          />
        </div>
        {error ? <div className="callout error">{error}</div> : null}
        <button type="submit" className="btn primary" disabled={busy || !password}>
          {m.pages.lockUnlock}
        </button>
      </form>
    </div>
  );
}
