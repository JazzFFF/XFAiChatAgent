import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { usePrefs } from "../../app/PrefsContext";
import { dbHealth, type DbHealth } from "../../api/db";
import { backupExportZip, backupRestoreZip } from "../../api/backup";
import { settingsGet, settingsSet } from "../../api/settings";
import {
  appLockClear,
  appLockSetPassword,
  appLockStatus,
  localApiSetEnabled,
  localApiStatus,
  localApiRegenerateToken,
  type LocalApiStatus,
} from "../../api/plugin";
import { InvokeAppError } from "../../api/client";
import { localizeAppError } from "../../api/localizeError";
import type { ThemeMode } from "../../i18n/types";

export function SettingsPage() {
  const { messages: m, locale, setLocale, theme, setTheme } = usePrefs();
  const [health, setHealth] = useState<DbHealth | null>(null);
  const [healthErr, setHealthErr] = useState("");
  const [busy, setBusy] = useState(false);
  const [searchProvider, setSearchProvider] = useState("duckduckgo");
  const [searchKey, setSearchKey] = useState("");
  const [searchEndpoint, setSearchEndpoint] = useState("");
  const [searchSaved, setSearchSaved] = useState("");
  const [sttEndpoint, setSttEndpoint] = useState(
    "https://api.openai.com/v1/audio/transcriptions",
  );
  const [sttKey, setSttKey] = useState("");
  const [sttModel, setSttModel] = useState("whisper-1");
  const [sttSaved, setSttSaved] = useState("");
  const [lockEnabled, setLockEnabled] = useState(false);
  const [lockPw, setLockPw] = useState("");
  const [lockPw2, setLockPw2] = useState("");
  const [lockMsg, setLockMsg] = useState("");
  const [apiStatus, setApiStatus] = useState<LocalApiStatus | null>(null);
  const [apiToken, setApiToken] = useState("");
  const [apiPort, setApiPort] = useState(1462);
  const [apiBind, setApiBind] = useState("127.0.0.1");
  const [apiMsg, setApiMsg] = useState("");
  const [rigorousMode, setRigorousMode] = useState(true);
  const [rigorousSaved, setRigorousSaved] = useState("");

  async function refreshHealth() {
    try {
      const h = await dbHealth();
      setHealth(h);
      setHealthErr("");
    } catch (e) {
      setHealth(null);
      if (e instanceof InvokeAppError) {
        setHealthErr(localizeAppError(e.payload, m).detail);
      } else {
        setHealthErr(String(e));
      }
    }
  }

  async function refreshLockAndApi() {
    try {
      const [ls, as, tok] = await Promise.all([
        appLockStatus(),
        localApiStatus(),
        settingsGet<string>("local_api.token"),
      ]);
      setLockEnabled(ls.enabled);
      setApiStatus(as);
      if (as.port) setApiPort(as.port);
      if (as.bind) setApiBind(as.bind);
      if (tok) setApiToken(tok);
    } catch {
      /* ignore */
    }
  }

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const h = await dbHealth();
        if (!cancelled) {
          setHealth(h);
          setHealthErr("");
        }
      } catch (e) {
        if (cancelled) return;
        setHealth(null);
        if (e instanceof InvokeAppError) {
          setHealthErr(localizeAppError(e.payload, m).detail);
        } else {
          setHealthErr(String(e));
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [m]);

  useEffect(() => {
    void (async () => {
      try {
        const [p, k, e, se, sk, sm, rg] = await Promise.all([
          settingsGet<string>("web_search.provider"),
          settingsGet<string>("web_search.api_key"),
          settingsGet<string>("web_search.endpoint"),
          settingsGet<string>("stt.endpoint"),
          settingsGet<string>("stt.api_key"),
          settingsGet<string>("stt.model"),
          settingsGet<boolean>("chat.rigorous_mode"),
        ]);
        if (p) setSearchProvider(p);
        if (k) setSearchKey(k);
        if (e) setSearchEndpoint(e);
        if (se) setSttEndpoint(se);
        if (sk) setSttKey(sk);
        if (sm) setSttModel(sm);
        if (typeof rg === "boolean") setRigorousMode(rg);
      } catch {
        /* ignore */
      }
    })();
  }, []);

  useEffect(() => {
    void refreshLockAndApi();
  }, []);

  useEffect(() => {
    if (window.location.hash === "#about") {
      document.getElementById("about")?.scrollIntoView({ behavior: "smooth" });
    }
  }, []);

  async function onBackupExport() {
    setBusy(true);
    try {
      const r = await backupExportZip();
      window.alert(`${m.pages.backupDone}\n${r.path}`);
    } catch (e) {
      if (e instanceof InvokeAppError && e.payload.code === "CANCELLED") return;
      if (e instanceof InvokeAppError) {
        window.alert(localizeAppError(e.payload, m).detail);
      } else {
        window.alert(String(e));
      }
    } finally {
      setBusy(false);
    }
  }

  async function onBackupRestore() {
    if (!window.confirm(m.pages.backupRestoreConfirm)) return;
    setBusy(true);
    try {
      await backupRestoreZip();
      await refreshHealth();
      window.alert(m.pages.restoreDone);
    } catch (e) {
      if (e instanceof InvokeAppError && e.payload.code === "CANCELLED") return;
      if (e instanceof InvokeAppError) {
        window.alert(localizeAppError(e.payload, m).detail);
      } else {
        window.alert(String(e));
      }
    } finally {
      setBusy(false);
    }
  }

  async function onSaveSearch() {
    try {
      await settingsSet("web_search.provider", searchProvider);
      await settingsSet("web_search.api_key", searchKey);
      await settingsSet("web_search.endpoint", searchEndpoint);
      setSearchSaved(m.pages.searchSaved);
      setTimeout(() => setSearchSaved(""), 2000);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        window.alert(localizeAppError(e.payload, m).detail);
      } else {
        window.alert(String(e));
      }
    }
  }

  async function onSaveStt() {
    try {
      await settingsSet("stt.endpoint", sttEndpoint.trim());
      await settingsSet("stt.api_key", sttKey);
      await settingsSet("stt.model", sttModel.trim() || "whisper-1");
      setSttSaved(m.pages.searchSaved);
      setTimeout(() => setSttSaved(""), 2000);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        window.alert(localizeAppError(e.payload, m).detail);
      } else {
        window.alert(String(e));
      }
    }
  }

  async function onSaveRigorous() {
    try {
      await settingsSet("chat.rigorous_mode", rigorousMode);
      setRigorousSaved(m.pages.searchSaved);
      setTimeout(() => setRigorousSaved(""), 2000);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        window.alert(localizeAppError(e.payload, m).detail);
      } else {
        window.alert(String(e));
      }
    }
  }

  async function onSetLock() {
    setLockMsg("");
    if (lockPw.length < 4) {
      setLockMsg(m.pages.lockTooShort);
      return;
    }
    if (lockPw !== lockPw2) {
      setLockMsg(m.pages.lockMismatch);
      return;
    }
    try {
      await appLockSetPassword(lockPw);
      setLockEnabled(true);
      setLockPw("");
      setLockPw2("");
      setLockMsg(m.pages.lockSetOk);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setLockMsg(localizeAppError(e.payload, m).detail);
      } else {
        setLockMsg(String(e));
      }
    }
  }

  async function onClearLock() {
    setLockMsg("");
    try {
      await appLockClear(lockPw);
      setLockEnabled(false);
      setLockPw("");
      setLockPw2("");
      setLockMsg(m.pages.lockCleared);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setLockMsg(localizeAppError(e.payload, m).detail);
      } else {
        setLockMsg(String(e));
      }
    }
  }

  async function onToggleLocalApi(enabled: boolean) {
    setApiMsg("");
    if (enabled && apiBind === "0.0.0.0") {
      const ok = window.confirm(m.pages.localApiLanConfirm);
      if (!ok) return;
    }
    try {
      const s = await localApiSetEnabled(enabled, apiPort, apiBind);
      setApiStatus(s);
      if (s.bind) setApiBind(s.bind);
      const tok = await settingsGet<string>("local_api.token");
      if (tok) setApiToken(tok);
      setApiMsg(enabled ? m.pages.localApiOn : m.pages.localApiOff);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setApiMsg(localizeAppError(e.payload, m).detail);
      } else {
        setApiMsg(String(e));
      }
    }
  }

  async function onRegenApiToken() {
    setApiMsg("");
    try {
      const s = await localApiRegenerateToken();
      setApiStatus(s);
      const tok = await settingsGet<string>("local_api.token");
      if (tok) setApiToken(tok);
      setApiMsg(m.pages.localApiTokenRegenOk);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setApiMsg(localizeAppError(e.payload, m).detail);
      } else {
        setApiMsg(String(e));
      }
    }
  }

  const shortcuts = [
    { action: m.pages.shortcutSend, keys: "Enter" },
    { action: m.pages.shortcutNewChat, keys: "Ctrl+N" },
    { action: m.pages.shortcutSearch, keys: "Ctrl+K" },
    { action: m.pages.shortcutStop, keys: "Esc" },
    { action: m.pages.shortcutLocale, keys: "Ctrl+Shift+L" },
  ];

  return (
    <>
      <header className="page-header">
        <div>
          <h1>{m.pages.settingsTitle}</h1>
          <p className="sub">{m.pages.settingsSub}</p>
        </div>
        <div className="page-actions">
          <Link className="btn" to="/">
            {m.pages.backToChat}
          </Link>
        </div>
      </header>

      <div className="content settings-content">
        <section className="ms-step">
          <h2>{m.pages.appearanceSection}</h2>
          <div className="ms-row">
            <div className="field">
              <label htmlFor="theme">{m.pages.theme}</label>
              <select
                id="theme"
                value={theme}
                onChange={(e) => setTheme(e.target.value as ThemeMode)}
              >
                <option value="system">{m.pages.themeSystem}</option>
                <option value="light">{m.pages.themeLight}</option>
                <option value="dark">{m.pages.themeDark}</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="lang">{m.pages.language}</label>
              <select
                id="lang"
                value={locale}
                onChange={(e) => setLocale(e.target.value === "en" ? "en" : "zh")}
              >
                <option value="zh">简体中文</option>
                <option value="en">English</option>
              </select>
            </div>
          </div>
        </section>

        <section className="ms-step">
          <h2>{m.pages.rigorousSection}</h2>
          <p className="settings-meta">{m.pages.rigorousHint}</p>
          <label
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: 8,
              marginBottom: 12,
            }}
          >
            <input
              type="checkbox"
              checked={rigorousMode}
              onChange={(e) => setRigorousMode(e.target.checked)}
            />
            {m.pages.rigorousEnable}
          </label>
          <div>
            <button
              type="button"
              className="btn primary"
              onClick={() => void onSaveRigorous()}
            >
              {m.pages.rigorousSave}
            </button>
          </div>
          {rigorousSaved ? <p className="settings-meta">{rigorousSaved}</p> : null}
        </section>

        <section className="ms-step">
          <h2>{m.pages.lockSection}</h2>
          <p className="settings-meta">
            {lockEnabled ? m.pages.lockEnabled : m.pages.lockDisabled}
          </p>
          <div className="ms-row">
            <div className="field">
              <label htmlFor="lock-pw">{m.pages.lockPassword}</label>
              <input
                id="lock-pw"
                type="password"
                value={lockPw}
                onChange={(e) => setLockPw(e.target.value)}
                autoComplete="new-password"
              />
            </div>
            <div className="field">
              <label htmlFor="lock-pw2">{m.pages.lockConfirm}</label>
              <input
                id="lock-pw2"
                type="password"
                value={lockPw2}
                onChange={(e) => setLockPw2(e.target.value)}
                autoComplete="new-password"
              />
            </div>
          </div>
          <div className="ms-row" style={{ gap: 8 }}>
            <button type="button" className="btn primary" onClick={() => void onSetLock()}>
              {m.pages.lockSet}
            </button>
            <button
              type="button"
              className="btn"
              disabled={!lockEnabled}
              onClick={() => void onClearLock()}
            >
              {m.pages.lockClear}
            </button>
          </div>
          {lockMsg ? <p className="settings-meta">{lockMsg}</p> : null}
        </section>

        <section className="ms-step">
          <h2>{m.pages.localApiSection}</h2>
          <p className="settings-meta">{m.pages.localApiHint}</p>
          {apiBind === "0.0.0.0" ? (
            <p className="settings-meta" style={{ color: "var(--danger, #b45309)" }}>
              {m.pages.localApiLanWarn}
            </p>
          ) : null}
          <div className="ms-row">
            <div className="field">
              <label htmlFor="api-bind">{m.pages.localApiBind}</label>
              <select
                id="api-bind"
                value={apiBind}
                onChange={(e) => setApiBind(e.target.value)}
              >
                <option value="127.0.0.1">{m.pages.localApiBindLoopback}</option>
                <option value="0.0.0.0">{m.pages.localApiBindLan}</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="api-port">{m.pages.localApiPort}</label>
              <input
                id="api-port"
                type="number"
                min={1024}
                max={65535}
                value={apiPort}
                onChange={(e) => setApiPort(Number(e.target.value) || 1462)}
              />
            </div>
          </div>
          <div className="field">
            <label htmlFor="api-token">{m.pages.localApiToken}</label>
            <input id="api-token" readOnly value={apiToken || "—"} />
          </div>
          <p className="settings-meta">
            {apiStatus?.listening
              ? `${apiStatus.listenAddr ?? `${apiStatus.bind}:${apiStatus.port ?? apiPort}`} · listening`
              : "not listening"}
          </p>
          <div className="ms-row" style={{ gap: 8 }}>
            <button
              type="button"
              className="btn primary"
              onClick={() => void onToggleLocalApi(true)}
            >
              {m.pages.localApiEnable}
            </button>
            <button type="button" className="btn" onClick={() => void onToggleLocalApi(false)}>
              {m.pages.localApiDisable}
            </button>
            <button type="button" className="btn" onClick={() => void onRegenApiToken()}>
              {m.pages.localApiTokenRegen}
            </button>
          </div>
          {apiMsg ? <p className="settings-meta">{apiMsg}</p> : null}
        </section>

        <section className="ms-step">
          <h2>{m.pages.searchSection}</h2>
          <p className="settings-meta">{m.pages.searchHint}</p>
          <div className="ms-row">
            <div className="field">
              <label htmlFor="search-provider">{m.pages.searchProvider}</label>
              <select
                id="search-provider"
                value={searchProvider}
                onChange={(e) => setSearchProvider(e.target.value)}
              >
                <option value="duckduckgo">DuckDuckGo (no key)</option>
                <option value="tavily">Tavily</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="search-key">{m.pages.searchApiKey}</label>
              <input
                id="search-key"
                type="password"
                value={searchKey}
                onChange={(e) => setSearchKey(e.target.value)}
                placeholder="Tavily API key (optional)"
              />
            </div>
          </div>
          <div className="field">
            <label htmlFor="search-endpoint">{m.pages.searchEndpoint}</label>
            <input
              id="search-endpoint"
              value={searchEndpoint}
              onChange={(e) => setSearchEndpoint(e.target.value)}
              placeholder="https://api.tavily.com/search"
            />
          </div>
          <button type="button" className="btn primary" onClick={() => void onSaveSearch()}>
            {m.pages.saveSearch}
          </button>
          {searchSaved ? <p className="settings-meta">{searchSaved}</p> : null}
        </section>

        <section className="ms-step">
          <h2>{m.pages.sttSection}</h2>
          <p className="settings-meta">{m.pages.sttHint}</p>
          <div className="field">
            <label htmlFor="stt-endpoint">{m.pages.sttEndpoint}</label>
            <input
              id="stt-endpoint"
              value={sttEndpoint}
              onChange={(e) => setSttEndpoint(e.target.value)}
              placeholder="https://api.openai.com/v1/audio/transcriptions"
            />
          </div>
          <div className="ms-row">
            <div className="field">
              <label htmlFor="stt-key">{m.pages.sttApiKey}</label>
              <input
                id="stt-key"
                type="password"
                value={sttKey}
                onChange={(e) => setSttKey(e.target.value)}
              />
            </div>
            <div className="field">
              <label htmlFor="stt-model">{m.pages.sttModel}</label>
              <input
                id="stt-model"
                value={sttModel}
                onChange={(e) => setSttModel(e.target.value)}
                placeholder="whisper-1"
              />
            </div>
          </div>
          <button type="button" className="btn primary" onClick={() => void onSaveStt()}>
            {m.pages.saveStt}
          </button>
          {sttSaved ? <p className="settings-meta">{sttSaved}</p> : null}
        </section>

        <section className="ms-step">
          <h2>{m.pages.dataSection}</h2>
          <div className="field">
            <label htmlFor="datadir">{m.pages.dataDir}</label>
            <input id="datadir" readOnly value={health?.path ?? (healthErr || "…")} />
          </div>
          {health ? (
            <p className="settings-meta">
              schema v{health.schemaVersion} · providers {health.providerCount} · ok=
              {String(health.ok)}
            </p>
          ) : null}
          {healthErr ? <div className="callout error">{healthErr}</div> : null}
          <div className="callout ok">{m.pages.vaultHint}</div>
          <div className="callout">{m.pages.backupHint}</div>
          <div className="ms-row" style={{ marginTop: 12, gap: 8 }}>
            <button
              type="button"
              className="btn primary"
              disabled={busy}
              onClick={() => void onBackupExport()}
            >
              {m.pages.backupExport}
            </button>
            <button
              type="button"
              className="btn"
              disabled={busy}
              onClick={() => void onBackupRestore()}
            >
              {m.pages.backupRestore}
            </button>
          </div>
          <p className="settings-meta">{m.pages.uninstallHint}</p>
        </section>

        <section className="ms-step">
          <h2>{m.pages.shortcutsSection}</h2>
          <div className="table-wrap">
            <table className="data">
              <thead>
                <tr>
                  <th className="num">#</th>
                  <th>Action</th>
                  <th>Keys</th>
                </tr>
              </thead>
              <tbody>
                {shortcuts.map((row, i) => (
                  <tr key={row.keys}>
                    <td className="num">{i + 1}</td>
                    <td>{row.action}</td>
                    <td>
                      <code>{row.keys}</code>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        <section className="ms-step" id="about">
          <h2>{m.pages.about}</h2>
          <p className="settings-about">{m.pages.aboutBody}</p>
        </section>
      </div>
    </>
  );
}
