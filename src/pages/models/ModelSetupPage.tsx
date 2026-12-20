import { useCallback, useEffect, useMemo, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { usePrefs } from "../../app/PrefsContext";
import { InvokeAppError } from "../../api/client";
import { localizeAppError } from "../../api/localizeError";
import { modelList, modelRefresh, type Model } from "../../api/model";
import {
  providerClearKey,
  providerDelete,
  providerList,
  providerSetKey,
  providerTest,
  providerUpsert,
  type Provider,
} from "../../api/provider";
import {
  pluginDelete,
  pluginImportJson,
  pluginList,
  pluginSetEnabled,
  type Plugin,
} from "../../api/plugin";
import { clearOnboardingSkip } from "../../app/RequireProvider";

const DEFAULT_MODEL_KEY = "xfai.defaultModelRef";

type Preset = {
  id: string;
  label: string;
  kind: "openai_compat" | "ollama";
  baseUrl: string;
  keyUrl?: string;
  needsKey: boolean;
  recommend: { id: string; blurb: string }[];
};

const PRESETS: Preset[] = [
  {
    id: "deepseek",
    label: "DeepSeek",
    kind: "openai_compat",
    baseUrl: "https://api.deepseek.com",
    keyUrl: "https://platform.deepseek.com/api_keys",
    needsKey: true,
    recommend: [
      { id: "deepseek-chat", blurb: "Everyday chat" },
      { id: "deepseek-reasoner", blurb: "Stronger reasoning" },
    ],
  },
  {
    id: "openai",
    label: "OpenAI",
    kind: "openai_compat",
    baseUrl: "https://api.openai.com/v1",
    keyUrl: "https://platform.openai.com/api-keys",
    needsKey: true,
    recommend: [
      { id: "gpt-4o-mini", blurb: "Fast & affordable" },
      { id: "gpt-4o", blurb: "Flagship multimodal" },
    ],
  },
  {
    id: "openrouter",
    label: "OpenRouter",
    kind: "openai_compat",
    baseUrl: "https://openrouter.ai/api/v1",
    keyUrl: "https://openrouter.ai/keys",
    needsKey: true,
    recommend: [{ id: "openai/gpt-4o-mini", blurb: "Via OpenRouter" }],
  },
  {
    id: "nvidia",
    label: "NVIDIA (NIM)",
    kind: "openai_compat",
    baseUrl: "https://integrate.api.nvidia.com/v1",
    keyUrl: "https://build.nvidia.com/",
    needsKey: true,
    recommend: [
      {
        id: "meta/llama-3.3-70b-instruct",
        blurb: "Llama 3.3 70B via NIM",
      },
      {
        id: "meta/llama-3.1-8b-instruct",
        blurb: "Faster Llama 3.1 8B",
      },
      {
        id: "nvidia/llama-3.1-nemotron-70b-instruct",
        blurb: "Nemotron 70B instruct",
      },
    ],
  },
  {
    id: "ollama",
    label: "Ollama (local)",
    kind: "ollama",
    baseUrl: "http://127.0.0.1:11434",
    needsKey: false,
    recommend: [
      { id: "qwen3:8b", blurb: "Local Qwen3" },
      { id: "qwen2.5:7b", blurb: "Local multilingual" },
      { id: "llama3.1:8b-instruct-q4_0", blurb: "Local Llama" },
    ],
  },
  {
    id: "custom",
    label: "Custom OpenAI-compatible",
    kind: "openai_compat",
    baseUrl: "https://",
    needsKey: true,
    recommend: [],
  },
];

export function ModelSetupPage() {
  const { messages: m } = usePrefs();
  const navigate = useNavigate();

  const [providers, setProviders] = useState<Provider[]>([]);
  const [models, setModels] = useState<Model[]>([]);
  const [plugins, setPlugins] = useState<Plugin[]>([]);
  const [presetId, setPresetId] = useState("deepseek");
  const [providerId, setProviderId] = useState<string | null>(null);
  const [name, setName] = useState("DeepSeek");
  const [baseUrl, setBaseUrl] = useState("https://api.deepseek.com");
  const [timeoutSecs, setTimeoutSecs] = useState(120);
  const [keyInput, setKeyInput] = useState("");
  const [showKey, setShowKey] = useState(false);
  const [presetOpen, setPresetOpen] = useState(false);
  const [modelId, setModelId] = useState(
    () => localStorage.getItem(DEFAULT_MODEL_KEY)?.split("/")[1] ?? "",
  );
  const [modelSearch, setModelSearch] = useState("");
  const [catalogOpen, setCatalogOpen] = useState(true);
  const [status, setStatus] = useState("");
  const [err, setErr] = useState("");
  const [lastTest, setLastTest] = useState<string>("");
  /** User is editing a new preset — do not auto-bind first saved provider. */
  const [drafting, setDrafting] = useState(false);
  const [busy, setBusy] = useState(false);

  const preset = PRESETS.find((p) => p.id === presetId) ?? PRESETS[0];
  const activeProvider = providers.find((p) => p.id === providerId) ?? null;

  const load = useCallback(async () => {
    setErr("");
    try {
      const [plist, mlist] = await Promise.all([
        providerList(),
        modelList(providerId ?? undefined),
      ]);
      setProviders(plist);
      setModels(providerId ? mlist.filter((x) => x.providerId === providerId) : mlist);
      if (!providerId && !drafting && plist.length > 0) {
        const first = plist[0];
        setProviderId(first.id);
        setName(first.name);
        setBaseUrl(first.baseUrl);
        setTimeoutSecs(first.timeoutSecs);
        if (first.kind === "ollama") setPresetId("ollama");
      }
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setErr(localizeAppError(e.payload, m).detail);
      } else {
        setErr(String(e));
      }
    }
  }, [m, providerId, drafting]);

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    void (async () => {
      try {
        setPlugins(await pluginList());
      } catch {
        /* ignore until migration */
      }
    })();
  }, []);

  useEffect(() => {
    if (providerId) return;
    setName(preset.label);
    setBaseUrl(preset.baseUrl);
    if (preset.recommend[0]) {
      setModelId((prev) => prev || preset.recommend[0].id);
    }
  }, [presetId, providerId, preset]);

  const filteredModels = useMemo(() => {
    const q = modelSearch.trim().toLowerCase();
    if (!q) return models;
    return models.filter((x) => x.modelId.toLowerCase().includes(q));
  }, [models, modelSearch]);

  const recommendCards = useMemo(() => {
    if (models.length > 0) {
      return models.slice(0, 6).map((x) => ({
        id: x.modelId,
        blurb: x.displayName ?? x.modelId,
      }));
    }
    return preset.recommend;
  }, [models, preset.recommend]);

  function catchErr(e: unknown) {
    if (e instanceof InvokeAppError) {
      setErr(localizeAppError(e.payload, m).detail);
    } else {
      setErr(String(e));
    }
  }

  async function onTogglePlugin(p: Plugin, enabled: boolean) {
    try {
      const updated = await pluginSetEnabled(p.id, enabled);
      setPlugins((list) => list.map((x) => (x.id === updated.id ? updated : x)));
    } catch (e) {
      catchErr(e);
    }
  }

  async function onImportPlugin() {
    const raw = window.prompt(m.pages.pluginImportPrompt);
    if (raw == null) return;
    const text = raw.trim();
    if (!text) return;
    try {
      const json = JSON.parse(text) as unknown;
      const p = await pluginImportJson(json);
      setPlugins(await pluginList());
      window.alert(`${m.pages.pluginImportOk}: ${p.name} (${p.id})`);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        window.alert(localizeAppError(e.payload, m).detail);
      } else if (e instanceof SyntaxError) {
        window.alert(String(e));
      } else {
        window.alert(String(e));
      }
    }
  }

  async function onDeletePlugin(p: Plugin) {
    if (p.source !== "custom") return;
    if (!window.confirm(`${m.pages.pluginDeleteConfirm}「${p.name}」?`)) return;
    try {
      await pluginDelete(p.id);
      setPlugins(await pluginList());
    } catch (e) {
      catchErr(e);
    }
  }

  function findPresetProvider(p: Preset, list: Provider[]): Provider | undefined {
    if (p.id === "ollama") {
      return list.find((x) => x.kind === "ollama");
    }
    if (p.id === "custom") return undefined;
    return list.find(
      (x) =>
        x.kind === p.kind &&
        (x.baseUrl.replace(/\/$/, "") === p.baseUrl.replace(/\/$/, "") ||
          x.name === p.label),
    );
  }

  function applyPreset(p: Preset) {
    setPresetId(p.id);
    setPresetOpen(false);
    const existing = findPresetProvider(p, providers);
    if (existing) {
      setDrafting(false);
      setProviderId(existing.id);
      setName(existing.name);
      setBaseUrl(existing.baseUrl);
      setTimeoutSecs(existing.timeoutSecs);
      void modelList(existing.id)
        .then(setModels)
        .catch(() => undefined);
      return;
    }
    setDrafting(true);
    setProviderId(null);
    setName(p.label);
    setBaseUrl(p.baseUrl);
    setModels([]);
    if (p.recommend[0]) setModelId(p.recommend[0].id);
  }

  /** Persist current form; required before test/refresh. */
  async function ensureProviderSaved(): Promise<string> {
    const p = await providerUpsert({
      id: providerId ?? undefined,
      name: name.trim() || preset.label,
      kind: preset.kind,
      baseUrl: baseUrl.trim(),
      timeoutSecs,
    });
    setProviderId(p.id);
    setDrafting(false);
    if (keyInput.trim()) {
      await providerSetKey(p.id, keyInput.trim());
      setKeyInput("");
    }
    clearOnboardingSkip();
    await load();
    return p.id;
  }

  async function onSave() {
    setErr("");
    setBusy(true);
    try {
      await ensureProviderSaved();
      setStatus("Provider saved");
    } catch (e) {
      catchErr(e);
    } finally {
      setBusy(false);
    }
  }

  async function onTest() {
    setErr("");
    setBusy(true);
    setStatus("Testing…");
    try {
      const id = await ensureProviderSaved();
      const r = await providerTest(id);
      const msg = `OK · ${r.latencyMs} ms`;
      setLastTest(msg);
      setStatus(msg);
    } catch (e) {
      setStatus("");
      catchErr(e);
    } finally {
      setBusy(false);
    }
  }

  async function onRefresh() {
    setErr("");
    setBusy(true);
    setStatus("Refreshing models…");
    try {
      const id = await ensureProviderSaved();
      const list = await modelRefresh(id);
      setModels(list);
      setStatus(`Refreshed ${list.length} model(s)`);
      if (list[0] && !modelId) setModelId(list[0].modelId);
      if (list[0] && modelId) {
        const still = list.some((x) => x.modelId === modelId);
        if (!still) setModelId(list[0].modelId);
      }
    } catch (e) {
      setStatus("");
      catchErr(e);
    } finally {
      setBusy(false);
    }
  }

  async function onClearKey() {
    if (!providerId) return;
    if (!window.confirm("Clear API key for this provider?")) return;
    try {
      await providerClearKey(providerId);
      setStatus("Key cleared");
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  function onPickModel(id: string) {
    setModelId(id);
    if (providerId) {
      localStorage.setItem(DEFAULT_MODEL_KEY, `${providerId}/${id}`);
    }
  }

  async function onFinish() {
    setBusy(true);
    try {
      const id = await ensureProviderSaved();
      const mid = modelId || preset.recommend[0]?.id || "";
      if (mid) {
        setModelId(mid);
        localStorage.setItem(DEFAULT_MODEL_KEY, `${id}/${mid}`);
      }
      clearOnboardingSkip();
      navigate("/");
    } catch (e) {
      catchErr(e);
    } finally {
      setBusy(false);
    }
  }

  async function onSelectExisting(p: Provider) {
    setDrafting(false);
    setProviderId(p.id);
    setName(p.name);
    setBaseUrl(p.baseUrl);
    setTimeoutSecs(p.timeoutSecs);
    const match = PRESETS.find(
      (x) =>
        x.id !== "custom" &&
        x.kind === p.kind &&
        (p.baseUrl.includes(x.baseUrl.replace(/^https?:\/\//, "").split("/")[0]) ||
          p.name === x.label ||
          (x.id === "ollama" && p.kind === "ollama")),
    );
    if (match) setPresetId(match.id);
    else if (p.kind === "ollama") setPresetId("ollama");
    else setPresetId("custom");
    try {
      setModels(await modelList(p.id));
    } catch {
      /* ignore */
    }
  }

  async function onDeleteProvider(p: Provider) {
    if (!window.confirm(`Delete ${p.name}?`)) return;
    try {
      await providerDelete(p.id);
      if (providerId === p.id) {
        setProviderId(null);
        setDrafting(true);
      }
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  return (
    <>
      <header className="page-header">
        <div>
          <h1>{m.pages.modelsTitle}</h1>
          <p className="sub">{m.pages.modelsSub}</p>
        </div>
        <div className="page-actions">
          {preset.keyUrl ? (
            <a className="btn" href={preset.keyUrl} target="_blank" rel="noreferrer">
              {m.pages.getApiKey}
            </a>
          ) : null}
          <button
            type="button"
            className="btn danger"
            onClick={() => void onClearKey()}
            disabled={!activeProvider?.hasKey}
          >
            {m.pages.clearKey}
          </button>
        </div>
      </header>

      <div className="content">
        <div className="ms-page">
          {err ? <div className="callout error">{err}</div> : null}
          {status ? <div className="callout ok">{status}</div> : null}
          {drafting && !providerId ? (
            <div className="callout">
              New provider draft — Test / Refresh / Save will persist then connect to{" "}
              <code>{baseUrl}</code>
            </div>
          ) : null}

          <section className="ms-step">
            <h2>{m.pages.msStep1}</h2>
            <p className="hint">{m.pages.msStep1Hint}</p>
            <div className="ms-row">
              <div className="field">
                <label>{m.pages.provider}</label>
                <div className="select-demo">
                  <button
                    type="button"
                    className="btn trigger"
                    onClick={() => setPresetOpen((o) => !o)}
                  >
                    {preset.label} ▾
                  </button>
                  {presetOpen ? (
                    <div className="select-panel">
                      {PRESETS.map((p) => (
                        <button
                          key={p.id}
                          type="button"
                          className={p.id === presetId ? "opt selected" : "opt"}
                          onClick={() => applyPreset(p)}
                        >
                          {p.label}
                        </button>
                      ))}
                    </div>
                  ) : null}
                </div>
              </div>
              <div className="field">
                <label>{m.pages.timeoutSecs}</label>
                <input
                  type="number"
                  min={5}
                  max={600}
                  value={timeoutSecs}
                  onChange={(e) => setTimeoutSecs(Number(e.target.value) || 120)}
                />
              </div>
            </div>
            <div className="field">
              <label>{m.pages.displayName}</label>
              <input value={name} onChange={(e) => setName(e.target.value)} />
            </div>
            <div className="field">
              <label>
                {m.pages.apiKey}
                {activeProvider?.hasKey ? ` · ${m.pages.keyMasked}` : ""}
              </label>
              <div className="key-row">
                <input
                  className="mask"
                  type={showKey ? "text" : "password"}
                  value={keyInput}
                  placeholder={
                    activeProvider?.hasKey
                      ? `${m.pages.keyPlaceholderReplace} (${activeProvider.keyHint ?? "••••"})`
                      : m.pages.keyPlaceholder
                  }
                  onChange={(e) => setKeyInput(e.target.value)}
                  autoComplete="off"
                  disabled={!preset.needsKey && preset.id === "ollama"}
                />
                {preset.needsKey ? (
                  <button
                    type="button"
                    className="btn"
                    onClick={() => setShowKey((s) => !s)}
                  >
                    {showKey ? m.pages.hide : m.pages.show}
                  </button>
                ) : null}
              </div>
            </div>
            <div className="field">
              <label>Base URL</label>
              <input value={baseUrl} onChange={(e) => setBaseUrl(e.target.value)} />
            </div>
            {lastTest ? <div className="callout ok">{lastTest}</div> : null}
          </section>

          <section className="ms-step">
            <h2>{m.pages.msStep2}</h2>
            <p className="hint">{m.pages.msStep2Hint}</p>
            <div className="field">
              <label>Model ID</label>
              <input
                list="model-ids"
                value={modelId}
                onChange={(e) => onPickModel(e.target.value)}
              />
              <datalist id="model-ids">
                {models.map((x) => (
                  <option key={x.id} value={x.modelId} />
                ))}
                {preset.recommend.map((r) => (
                  <option key={r.id} value={r.id} />
                ))}
              </datalist>
            </div>
            {providerId && modelId ? (
              <p className="hint mono">
                modelRef: {providerId}/{modelId}
              </p>
            ) : null}
          </section>

          <section className="ms-step">
            <h2>{m.pages.msStep3}</h2>
            <p className="hint">{m.pages.msStep3Hint}</p>
            <div className="rec-grid">
              {recommendCards.map((r) => (
                <button
                  key={r.id}
                  type="button"
                  className={modelId === r.id ? "rec-card selected" : "rec-card"}
                  onClick={() => onPickModel(r.id)}
                >
                  <strong>{r.id}</strong>
                  <span className="rec-blurb">{r.blurb}</span>
                </button>
              ))}
            </div>
            <details
              open={catalogOpen}
              onToggle={(e) => setCatalogOpen((e.target as HTMLDetailsElement).open)}
              style={{ marginTop: 16 }}
            >
              <summary className="catalog-summary">{m.pages.openCatalog}</summary>
              <div className="toolbar">
                <input
                  placeholder={m.pages.searchModels}
                  value={modelSearch}
                  onChange={(e) => setModelSearch(e.target.value)}
                />
                <button type="button" className="btn" onClick={() => void onRefresh()}>
                  {m.pages.refreshModels}
                </button>
              </div>
              <div className="table-wrap">
                <table className="data">
                  <thead>
                    <tr>
                      <th className="num">#</th>
                      <th>Model ID</th>
                      <th />
                    </tr>
                  </thead>
                  <tbody>
                    {filteredModels.length === 0 ? (
                      <tr>
                        <td colSpan={3}>{m.pages.noModelsYet}</td>
                      </tr>
                    ) : (
                      filteredModels.map((x, i) => (
                        <tr key={x.id}>
                          <td className="num">{i + 1}</td>
                          <td>
                            <code>{x.modelId}</code>
                          </td>
                          <td className="ops">
                            <button type="button" onClick={() => onPickModel(x.modelId)}>
                              {m.pages.useModel}
                            </button>
                          </td>
                        </tr>
                      ))
                    )}
                  </tbody>
                </table>
              </div>
            </details>
          </section>

          {providers.length > 0 ? (
            <section className="ms-step">
              <h2>{m.pages.savedProviders}</h2>
              <ul className="provider-list">
                {providers.map((p) => (
                  <li key={p.id}>
                    <button type="button" className="linkish" onClick={() => void onSelectExisting(p)}>
                      {p.name}
                      <span className="hint">
                        {" "}
                        · {p.kind} · key {p.hasKey ? p.keyHint : "(none)"}
                      </span>
                    </button>
                    <button type="button" className="btn" onClick={() => void onDeleteProvider(p)}>
                      Delete
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          ) : null}

          <section className="ms-step" id="plugins">
            <h2>{m.pages.pluginsSection}</h2>
            <p className="hint">{m.pages.pluginsHint}</p>
            <p className="hint">{m.pages.pluginImportHint}</p>
            <div className="ms-row" style={{ gap: 8, marginBottom: 8 }}>
              <button type="button" className="btn" onClick={() => void onImportPlugin()}>
                {m.pages.pluginImportBtn}
              </button>
            </div>
            {plugins.length === 0 ? (
              <p className="settings-meta">{m.pages.pluginsEmpty}</p>
            ) : (
              <ul className="provider-list">
                {plugins.map((p) => (
                  <li key={p.id}>
                    <label style={{ display: "flex", alignItems: "center", gap: 8, flex: 1 }}>
                      <input
                        type="checkbox"
                        checked={p.enabled}
                        onChange={(e) => void onTogglePlugin(p, e.target.checked)}
                      />
                      <span>
                        {p.name}
                        <span className="hint">
                          {" "}
                          · {p.id} · {p.kind} · {p.source}
                        </span>
                      </span>
                    </label>
                    {p.source === "custom" ? (
                      <button
                        type="button"
                        className="btn"
                        onClick={() => void onDeletePlugin(p)}
                      >
                        {m.pages.pluginDeleteBtn}
                      </button>
                    ) : null}
                  </li>
                ))}
              </ul>
            )}
          </section>

          <div className="sticky-footer">
            <Link className="btn" to="/onboarding">
              {m.pages.backOnboarding}
            </Link>
            <button
              type="button"
              className="btn"
              disabled={busy}
              onClick={() => void onTest()}
            >
              {m.pages.testConnection}
            </button>
            <button
              type="button"
              className="btn"
              disabled={busy}
              onClick={() => void onRefresh()}
            >
              {m.pages.refreshModels}
            </button>
            <button
              type="button"
              className="btn primary"
              disabled={busy}
              onClick={() => void onSave()}
            >
              {m.pages.save}
            </button>
            <button
              type="button"
              className="btn primary"
              disabled={busy}
              onClick={() => void onFinish()}
            >
              {m.pages.enterChat}
            </button>
          </div>
        </div>
      </div>
    </>
  );
}
