import { useEffect, useState, type ReactNode } from "react";
import { Navigate, useLocation } from "react-router-dom";
import { providerList } from "../api/provider";

const SKIP_KEY = "xfai.skipOnboarding";

export function markOnboardingSkipped() {
  sessionStorage.setItem(SKIP_KEY, "1");
}

export function clearOnboardingSkip() {
  sessionStorage.removeItem(SKIP_KEY);
}

export function isOnboardingSkipped() {
  return sessionStorage.getItem(SKIP_KEY) === "1";
}

/** Redirect to /onboarding when no providers (unless user chose later). */
export function RequireProvider({ children }: { children: ReactNode }) {
  const location = useLocation();
  const [state, setState] = useState<"loading" | "ok" | "need">("loading");

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const list = await providerList();
        if (cancelled) return;
        if (list.length > 0 || isOnboardingSkipped()) {
          setState("ok");
        } else {
          setState("need");
        }
      } catch {
        if (!cancelled) setState("ok"); // fail open to avoid lockout
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [location.pathname]);

  if (state === "loading") {
    return (
      <div className="content">
        <p className="sub">…</p>
      </div>
    );
  }
  if (state === "need") {
    return <Navigate to="/onboarding" replace />;
  }
  return children;
}
