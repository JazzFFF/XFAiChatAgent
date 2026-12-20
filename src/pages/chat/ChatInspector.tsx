import { useMemo, useState } from "react";
import type { Model } from "../../api/model";
import { usePrefs } from "../../app/PrefsContext";

type Props = {
  modelRef: string;
  onModelRef: (v: string) => void;
  models: Model[];
  temperature: string;
  onTemperature: (v: string) => void;
  topP: string;
  onTopP: (v: string) => void;
  topK: string;
  onTopK: (v: string) => void;
  frequencyPenalty: string;
  onFrequencyPenalty: (v: string) => void;
  presencePenalty: string;
  onPresencePenalty: (v: string) => void;
  maxTokens: string;
  onMaxTokens: (v: string) => void;
  contextWindow: string;
  onContextWindow: (v: string) => void;
  onSaveParams: () => void;
  disabled: boolean;
  saveLabel: string;
  pluginsTitle?: string;
  pluginsHint?: string;
  pluginsInherit?: string;
  pluginsForceOn?: string;
  pluginsForceOff?: string;
  conversationPlugins?: {
    id: string;
    name: string;
    kind?: string;
    effective: boolean;
    overrideEnabled: boolean | null;
  }[];
  onPluginOverride?: (pluginId: string, enabled: boolean | null) => void;
};

type PresetId = "precise" | "balanced" | "creative" | "custom";

const PRESETS: Record<
  Exclude<PresetId, "custom">,
  { temperature: string; topP: string }
> = {
  precise: { temperature: "0.2", topP: "0.9" },
  balanced: { temperature: "0.7", topP: "1" },
  creative: { temperature: "1.1", topP: "1" },
};

function detectPreset(temperature: string, topP: string): PresetId {
  const t = Number(temperature);
  const p = topP.trim() === "" ? 1 : Number(topP);
  if (!Number.isFinite(t)) return "custom";
  for (const id of ["precise", "balanced", "creative"] as const) {
    const pret = Number(PRESETS[id].temperature);
    const prep = Number(PRESETS[id].topP);
    if (Math.abs(t - pret) < 0.05 && Math.abs((Number.isFinite(p) ? p : 1) - prep) < 0.05) {
      return id;
    }
  }
  return "custom";
}

function FieldHint({ children }: { children: string }) {
  return (
    <p
      className="hint"
      style={{ margin: "4px 0 0", fontSize: 12, lineHeight: 1.4, opacity: 0.85 }}
    >
      {children}
    </p>
  );
}

export function ChatInspector({
  modelRef,
  onModelRef,
  models,
  temperature,
  onTemperature,
  topP,
  onTopP,
  topK,
  onTopK,
  frequencyPenalty,
  onFrequencyPenalty,
  presencePenalty,
  onPresencePenalty,
  maxTokens,
  onMaxTokens,
  contextWindow,
  onContextWindow,
  onSaveParams,
  disabled,
  saveLabel,
  pluginsTitle = "Plugins (this chat)",
  pluginsHint = "Override global plugin switches for this conversation.",
  pluginsInherit = "Inherit",
  pluginsForceOn = "On",
  pluginsForceOff = "Off",
  conversationPlugins = [],
  onPluginOverride,
}: Props) {
  const { messages: m } = usePrefs();
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const options = models.map((mod) => ({
    value: `${mod.providerId}/${mod.modelId}`,
    label: mod.modelId,
  }));

  const preset = useMemo(
    () => detectPreset(temperature, topP),
    [temperature, topP],
  );

  function applyPreset(id: Exclude<PresetId, "custom">) {
    const p = PRESETS[id];
    onTemperature(p.temperature);
    onTopP(p.topP);
  }

  const presetHint =
    preset === "precise"
      ? m.pages.inspectorPresetPreciseHint
      : preset === "balanced"
        ? m.pages.inspectorPresetBalancedHint
        : preset === "creative"
          ? m.pages.inspectorPresetCreativeHint
          : m.pages.inspectorPanelHint;

  return (
    <aside className="inspector chat-inspector">
      <div className="inspector-tabs">
        <span className="inspector-tab active">{m.pages.inspectorTab}</span>
      </div>
      <div className="inspector-body">
        <p className="hint" style={{ marginTop: 0, fontSize: 12, lineHeight: 1.45 }}>
          {m.pages.inspectorPanelHint}
        </p>

        <h3>{m.pages.inspectorModel}</h3>
        <div className="field">
          <label htmlFor="insp-model">{m.pages.inspectorModelRef}</label>
          <select
            id="insp-model"
            value={modelRef}
            disabled={disabled}
            onChange={(e) => onModelRef(e.target.value)}
            style={{ maxWidth: "100%" }}
          >
            <option value="">{m.pages.inspectorSelectModel}</option>
            {options.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
          <FieldHint>{m.pages.inspectorModelHint}</FieldHint>
        </div>

        <h3>{m.pages.inspectorGeneration}</h3>
        <div className="field">
          <div style={{ marginBottom: 6, fontSize: 13 }}>{m.pages.inspectorPresetLabel}</div>
          <div className="view-toggle" role="group" style={{ width: "100%" }}>
            {(
              [
                ["precise", m.pages.inspectorPresetPrecise],
                ["balanced", m.pages.inspectorPresetBalanced],
                ["creative", m.pages.inspectorPresetCreative],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                className={preset === id ? "active" : undefined}
                disabled={disabled}
                onClick={() => applyPreset(id)}
                style={{ flex: 1 }}
              >
                {label}
              </button>
            ))}
          </div>
          {preset === "custom" ? (
            <p className="hint" style={{ marginTop: 6, fontSize: 12 }}>
              {m.pages.inspectorPresetCustom}
            </p>
          ) : null}
          <FieldHint>{presetHint}</FieldHint>
        </div>

        <div className="field">
          <label htmlFor="insp-temp">
            {m.pages.inspectorTemp}{" "}
            <span style={{ float: "right" }}>{temperature}</span>
          </label>
          <input
            id="insp-temp"
            type="range"
            min={0}
            max={2}
            step={0.1}
            value={Number(temperature) || 0}
            disabled={disabled}
            onChange={(e) => onTemperature(e.target.value)}
          />
          <FieldHint>{m.pages.inspectorTempHint}</FieldHint>
        </div>

        <button
          type="button"
          className="btn"
          style={{ width: "100%", marginBottom: 8 }}
          disabled={disabled}
          onClick={() => setAdvancedOpen((v) => !v)}
        >
          {advancedOpen ? m.pages.inspectorAdvancedHide : m.pages.inspectorAdvanced}
        </button>

        {advancedOpen ? (
          <>
            <div className="field">
              <label htmlFor="insp-topp">{m.pages.inspectorTopP}</label>
              <input
                id="insp-topp"
                value={topP}
                disabled={disabled}
                onChange={(e) => onTopP(e.target.value)}
              />
              <FieldHint>{m.pages.inspectorTopPHint}</FieldHint>
            </div>
            <div className="field">
              <label htmlFor="insp-topk">{m.pages.inspectorTopK}</label>
              <input
                id="insp-topk"
                value={topK}
                disabled={disabled}
                onChange={(e) => onTopK(e.target.value)}
                placeholder={m.pages.inspectorOptional}
              />
              <FieldHint>{m.pages.inspectorTopKHint}</FieldHint>
            </div>
            <div className="field">
              <label htmlFor="insp-freq">{m.pages.inspectorFreq}</label>
              <input
                id="insp-freq"
                value={frequencyPenalty}
                disabled={disabled}
                onChange={(e) => onFrequencyPenalty(e.target.value)}
                placeholder="-2…2"
              />
              <FieldHint>{m.pages.inspectorFreqHint}</FieldHint>
            </div>
            <div className="field">
              <label htmlFor="insp-pres">{m.pages.inspectorPres}</label>
              <input
                id="insp-pres"
                value={presencePenalty}
                disabled={disabled}
                onChange={(e) => onPresencePenalty(e.target.value)}
                placeholder="-2…2"
              />
              <FieldHint>{m.pages.inspectorPresHint}</FieldHint>
            </div>
            <div className="field">
              <label htmlFor="insp-max">{m.pages.inspectorMaxTokens}</label>
              <input
                id="insp-max"
                value={maxTokens}
                disabled={disabled}
                onChange={(e) => onMaxTokens(e.target.value)}
                placeholder={m.pages.inspectorOptional}
              />
              <FieldHint>{m.pages.inspectorMaxTokensHint}</FieldHint>
            </div>
            <div className="field">
              <label htmlFor="insp-ctx">{m.pages.inspectorCtx}</label>
              <input
                id="insp-ctx"
                value={contextWindow}
                disabled={disabled}
                onChange={(e) => onContextWindow(e.target.value)}
                placeholder="8192"
              />
              <FieldHint>{m.pages.inspectorCtxHint}</FieldHint>
            </div>
          </>
        ) : null}

        <button
          type="button"
          className="btn primary"
          style={{ width: "100%", marginTop: 8 }}
          disabled={disabled}
          onClick={onSaveParams}
        >
          {saveLabel}
        </button>

        <h3 style={{ marginTop: 16 }}>{pluginsTitle}</h3>
        <p className="empty-hint" style={{ fontSize: 12, marginBottom: 6, lineHeight: 1.45 }}>
          {pluginsHint}
        </p>
        <ul
          className="hint"
          style={{
            margin: "0 0 10px",
            paddingLeft: 18,
            fontSize: 12,
            lineHeight: 1.45,
            opacity: 0.9,
          }}
        >
          <li>
            <strong>{pluginsInherit}</strong>：{m.pages.convPluginsInheritHint}
          </li>
          <li>
            <strong>{pluginsForceOn}</strong>：{m.pages.convPluginsOnHint}
          </li>
          <li>
            <strong>{pluginsForceOff}</strong>：{m.pages.convPluginsOffHint}
          </li>
        </ul>
        {conversationPlugins.length === 0 ? (
          <p className="empty-hint" style={{ fontSize: 12 }}>
            —
          </p>
        ) : (
          <ul style={{ listStyle: "none", padding: 0, margin: 0 }}>
            {conversationPlugins.map((p) => {
              const mode =
                p.overrideEnabled === true
                  ? "on"
                  : p.overrideEnabled === false
                    ? "off"
                    : "inherit";
              const kind = (p.kind || p.id || "").trim();
              const toolHint =
                kind === "current_time"
                  ? m.pages.pluginDescCurrentTime
                  : kind === "http_get"
                    ? m.pages.pluginDescHttpGet
                    : kind === "calc"
                      ? m.pages.pluginDescCalc
                      : kind === "uuid_gen"
                        ? m.pages.pluginDescUuid
                        : kind === "json_format"
                          ? m.pages.pluginDescJson
                          : kind === "web_search"
                            ? m.pages.pluginDescWebSearch
                            : m.pages.pluginDescCustom;
              return (
                <li
                  key={p.id}
                  style={{
                    display: "flex",
                    flexDirection: "column",
                    gap: 4,
                    marginBottom: 14,
                  }}
                >
                  <span style={{ fontSize: 13, fontWeight: 600 }}>
                    {p.name}
                    <span className="hint" style={{ fontWeight: 400 }}>
                      {" "}
                      ·{" "}
                      {p.effective
                        ? m.pages.convPluginsEffectiveOn
                        : m.pages.convPluginsEffectiveOff}
                    </span>
                  </span>
                  <p
                    className="hint"
                    style={{ margin: 0, fontSize: 12, lineHeight: 1.4, opacity: 0.9 }}
                  >
                    {toolHint}
                  </p>
                  <select
                    value={mode}
                    disabled={disabled || !onPluginOverride}
                    onChange={(e) => {
                      const v = e.target.value;
                      const enabled =
                        v === "on" ? true : v === "off" ? false : null;
                      onPluginOverride?.(p.id, enabled);
                    }}
                    style={{ maxWidth: "100%" }}
                    aria-label={p.name}
                  >
                    <option value="inherit">{pluginsInherit}</option>
                    <option value="on">{pluginsForceOn}</option>
                    <option value="off">{pluginsForceOff}</option>
                  </select>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </aside>
  );
}
