import { useCallback, useEffect, useState } from "react";
import { useSearchParams } from "react-router-dom";
import { usePrefs } from "../../app/PrefsContext";
import { InvokeAppError } from "../../api/client";
import { localizeAppError } from "../../api/localizeError";
import {
  characterDelete,
  characterList,
  characterUpsert,
  promptCategories,
  promptDelete,
  promptDeleteCategory,
  promptList,
  promptRender,
  promptUpsert,
  type Character,
  type Prompt,
} from "../../api/prompt";
import { DataTable, type DataColumn } from "../../components/DataTable";

type Tab = "prompts" | "characters";

type PromptModal = {
  open: boolean;
  id: string | null;
  title: string;
  category: string;
  body: string;
  formErr: string;
};

type CharModal = {
  open: boolean;
  id: string | null;
  name: string;
  systemPrompt: string;
  formErr: string;
};

const emptyPromptModal = (): PromptModal => ({
  open: false,
  id: null,
  title: "",
  category: "",
  body: "你好 {{name}}，请协助处理 {{topic}}。",
  formErr: "",
});

const emptyCharModal = (): CharModal => ({
  open: false,
  id: null,
  name: "",
  systemPrompt: "你是一个乐于助人的助手。",
  formErr: "",
});

function formatUpdated(iso: string): string {
  try {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return iso;
    return d.toLocaleString();
  } catch {
    return iso;
  }
}

export function PromptsPage() {
  const { messages: m } = usePrefs();
  const [searchParams] = useSearchParams();
  const [tab, setTab] = useState<Tab>(() =>
    searchParams.get("tab") === "characters" ? "characters" : "prompts",
  );
  const [prompts, setPrompts] = useState<Prompt[]>([]);
  const [categories, setCategories] = useState<string[]>([]);
  const [characters, setCharacters] = useState<Character[]>([]);
  const [filterCat, setFilterCat] = useState("");
  const [err, setErr] = useState("");
  const [status, setStatus] = useState("");
  const [promptModal, setPromptModal] = useState<PromptModal>(emptyPromptModal);
  const [charModal, setCharModal] = useState<CharModal>(emptyCharModal);

  useEffect(() => {
    if (searchParams.get("tab") === "characters") setTab("characters");
    else if (searchParams.get("tab") === "prompts") setTab("prompts");
  }, [searchParams]);

  const load = useCallback(async () => {
    setErr("");
    try {
      const [p, cats, chars] = await Promise.all([
        promptList(filterCat || undefined),
        promptCategories(),
        characterList(),
      ]);
      setPrompts(p);
      setCategories(cats);
      setCharacters(chars);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setErr(localizeAppError(e.payload, m).detail);
      } else {
        setErr(String(e));
      }
    }
  }, [filterCat, m]);

  useEffect(() => {
    void load();
  }, [load]);

  function catchErr(e: unknown) {
    if (e instanceof InvokeAppError) {
      setErr(localizeAppError(e.payload, m).detail);
    } else {
      setErr(String(e));
    }
  }

  function openNewPrompt() {
    setPromptModal({ ...emptyPromptModal(), open: true });
  }

  function openEditPrompt(p: Prompt) {
    setPromptModal({
      open: true,
      id: p.id,
      title: p.title,
      category: p.category ?? "",
      body: p.body,
      formErr: "",
    });
  }

  async function savePromptModal() {
    if (!promptModal.title.trim()) {
      setPromptModal((s) => ({
        ...s,
        formErr: m.pages.promptTitleRequired,
      }));
      return;
    }
    try {
      await promptUpsert({
        id: promptModal.id ?? undefined,
        title: promptModal.title.trim(),
        category: promptModal.category.trim() || null,
        body: promptModal.body,
      });
      setPromptModal(emptyPromptModal());
      setStatus(m.pages.promptSaved);
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onTryRender(p: Prompt) {
    const values: Record<string, string> = {};
    for (const v of p.variables) {
      const filled = window.prompt(`{{${v}}}`, "");
      if (filled == null) return;
      values[v] = filled;
    }
    try {
      const r = await promptRender(p.id, values);
      setStatus(r.body);
      setErr("");
    } catch (e) {
      catchErr(e);
    }
  }

  async function onDeletePrompt(p: Prompt) {
    if (!window.confirm(`${m.pages.actionDelete} “${p.title}”?`)) return;
    try {
      await promptDelete(p.id);
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onBatchDeletePrompts(ids: string[]) {
    try {
      for (const id of ids) {
        await promptDelete(id);
      }
      setStatus(
        m.table.deleteConfirm.replace("{n}", String(ids.length)),
      );
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onDeleteCategory(cat: string) {
    if (!window.confirm(`${m.pages.clearCategory} “${cat}”?`)) {
      return;
    }
    try {
      const n = await promptDeleteCategory(cat);
      setStatus(`${m.pages.clearCategory}: ${n}`);
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  function openNewCharacter() {
    setCharModal({ ...emptyCharModal(), open: true });
  }

  function openEditCharacter(c: Character) {
    setCharModal({
      open: true,
      id: c.id,
      name: c.name,
      systemPrompt: c.systemPrompt,
      formErr: "",
    });
  }

  async function saveCharModal() {
    if (!charModal.name.trim()) {
      setCharModal((s) => ({ ...s, formErr: m.pages.charNameRequired }));
      return;
    }
    try {
      await characterUpsert({
        id: charModal.id ?? undefined,
        name: charModal.name.trim(),
        systemPrompt: charModal.systemPrompt,
      });
      setCharModal(emptyCharModal());
      setStatus(m.pages.characterSaved);
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onDeleteCharacter(c: Character) {
    if (!window.confirm(`${m.pages.actionDelete} “${c.name}”?`)) return;
    try {
      await characterDelete(c.id);
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onBatchDeleteCharacters(ids: string[]) {
    try {
      for (const id of ids) {
        await characterDelete(id);
      }
      setStatus(
        m.table.deleteConfirm.replace("{n}", String(ids.length)),
      );
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  const promptColumns: DataColumn<Prompt>[] = [
    {
      id: "title",
      header: m.pages.colTitle,
      sortable: true,
      sortValue: (r) => r.title,
      render: (r) => (
        <strong>
          {r.title}
          {r.id.startsWith("builtin-") ? (
            <span className="hint"> · {m.pages.builtinBadge}</span>
          ) : null}
        </strong>
      ),
    },
    {
      id: "category",
      header: m.pages.colCategory,
      sortable: true,
      sortValue: (r) => r.category ?? "",
      render: (r) => r.category ?? "—",
    },
    {
      id: "variables",
      header: m.pages.colVariables,
      render: (r) =>
        r.variables.length ? (
          <code>{r.variables.map((v) => `{{${v}}}`).join(" ")}</code>
        ) : (
          "—"
        ),
    },
    {
      id: "updated",
      header: m.pages.colUpdated,
      sortable: true,
      sortValue: (r) => r.updatedAt,
      render: (r) => formatUpdated(r.updatedAt),
    },
    {
      id: "ops",
      header: m.pages.colActions,
      className: "ops",
      render: (r) => (
        <>
          <button type="button" onClick={() => void onTryRender(r)}>
            {m.pages.actionPreview}
          </button>
          <button type="button" onClick={() => openEditPrompt(r)}>
            {m.pages.actionEdit}
          </button>
          <button type="button" onClick={() => void onDeletePrompt(r)}>
            {m.pages.actionDelete}
          </button>
        </>
      ),
    },
  ];

  const charColumns: DataColumn<Character>[] = [
    {
      id: "name",
      header: m.pages.colName,
      sortable: true,
      sortValue: (r) => r.name,
      render: (r) => (
        <strong>
          {r.name}
          {r.id.startsWith("builtin-") ? (
            <span className="hint"> · {m.pages.builtinBadge}</span>
          ) : null}
        </strong>
      ),
    },
    {
      id: "system",
      header: m.pages.colSystemPrompt,
      render: (r) => (
        <span className="cell-clip" title={r.systemPrompt}>
          {r.systemPrompt}
        </span>
      ),
    },
    {
      id: "updated",
      header: m.pages.colUpdated,
      sortable: true,
      sortValue: (r) => r.updatedAt,
      render: (r) => formatUpdated(r.updatedAt),
    },
    {
      id: "ops",
      header: m.pages.colActions,
      className: "ops",
      render: (r) => (
        <>
          <button type="button" onClick={() => openEditCharacter(r)}>
            {m.pages.actionEdit}
          </button>
          <button type="button" onClick={() => void onDeleteCharacter(r)}>
            {m.pages.actionDelete}
          </button>
        </>
      ),
    },
  ];

  return (
    <>
      <header className="page-header">
        <div>
          <h1>
            {tab === "prompts"
              ? m.pages.promptsTitle
              : m.pages.charactersTitle}
          </h1>
          <p className="sub">
            {tab === "prompts" ? m.pages.promptsSub : m.pages.charactersSub}
          </p>
        </div>
        <div className="page-actions">
          <div className="view-toggle" role="tablist">
            <button
              type="button"
              className={tab === "prompts" ? "active" : undefined}
              onClick={() => setTab("prompts")}
            >
              {m.pages.tabPrompts}
            </button>
            <button
              type="button"
              className={tab === "characters" ? "active" : undefined}
              onClick={() => setTab("characters")}
            >
              {m.pages.tabCharacters}
            </button>
          </div>
          {tab === "prompts" ? (
            <button type="button" className="btn primary" onClick={openNewPrompt}>
              {m.pages.newPrompt}
            </button>
          ) : (
            <button
              type="button"
              className="btn primary"
              onClick={openNewCharacter}
            >
              {m.pages.newCharacter}
            </button>
          )}
        </div>
      </header>

      <div className="content">
        {err ? (
          <p className="callout error" style={{ marginBottom: 12 }}>
            {err}
          </p>
        ) : null}
        {status ? <pre className="status-pre">{status}</pre> : null}

        {tab === "prompts" ? (
          <DataTable
            rows={prompts}
            getRowId={(r) => r.id}
            columns={promptColumns}
            searchPlaceholder={m.pages.searchPrompts}
            searchFilter={(r, q) => {
              const hay = `${r.title} ${r.category ?? ""} ${r.body}`.toLowerCase();
              return hay.includes(q);
            }}
            onBatchDelete={onBatchDeletePrompts}
            emptyText={
              prompts.length === 0
                ? m.pages.promptsEmpty
                : m.pages.promptsNoMatch
            }
            toolbarExtra={
              <>
                <select
                  value={filterCat}
                  onChange={(e) => setFilterCat(e.target.value)}
                  aria-label={m.pages.colCategory}
                  style={{ height: 34 }}
                >
                  <option value="">{m.pages.allCategories}</option>
                  {categories.map((c) => (
                    <option key={c} value={c}>
                      {c}
                    </option>
                  ))}
                </select>
                {filterCat ? (
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void onDeleteCategory(filterCat)}
                  >
                    {m.pages.clearCategory}
                  </button>
                ) : null}
              </>
            }
            renderCard={(r) => (
              <>
                <h3>{r.title}</h3>
                <p>
                  {r.category ?? m.pages.uncategorized}
                  {r.variables.length
                    ? ` · ${r.variables.map((v) => `{{${v}}}`).join(" ")}`
                    : ""}
                </p>
                <p className="card-body-preview">{r.body.slice(0, 120)}</p>
                <div className="card-actions">
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void onTryRender(r)}
                  >
                    {m.pages.actionPreview}
                  </button>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => openEditPrompt(r)}
                  >
                    {m.pages.actionEdit}
                  </button>
                </div>
              </>
            )}
          />
        ) : (
          <DataTable
            rows={characters}
            getRowId={(r) => r.id}
            columns={charColumns}
            searchPlaceholder={m.pages.searchCharacters}
            searchFilter={(r, q) =>
              `${r.name} ${r.systemPrompt}`.toLowerCase().includes(q)
            }
            onBatchDelete={onBatchDeleteCharacters}
            emptyText={
              characters.length === 0
                ? m.pages.charactersEmpty
                : m.pages.charactersNoMatch
            }
            renderCard={(r) => (
              <>
                <h3>{r.name}</h3>
                <p>{r.systemPrompt.slice(0, 140)}</p>
                <div className="card-actions">
                  <button
                    type="button"
                    className="btn"
                    onClick={() => openEditCharacter(r)}
                  >
                    {m.pages.actionEdit}
                  </button>
                </div>
              </>
            )}
          />
        )}
      </div>

      {promptModal.open ? (
        <div
          className="modal-backdrop"
          role="presentation"
          onClick={() => setPromptModal(emptyPromptModal())}
        >
          <div
            className="modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="prompt-modal-title"
            onClick={(e) => e.stopPropagation()}
          >
            <h2 id="prompt-modal-title">
              {promptModal.id ? m.pages.editPrompt : m.pages.newPrompt}
            </h2>
            {promptModal.formErr ? (
              <div className="callout error">{promptModal.formErr}</div>
            ) : null}
            <div className="ms-row">
              <div className="field">
                <label htmlFor="ptitle">{m.pages.colTitle}</label>
                <input
                  id="ptitle"
                  value={promptModal.title}
                  onChange={(e) =>
                    setPromptModal((s) => ({
                      ...s,
                      title: e.target.value,
                      formErr: "",
                    }))
                  }
                  placeholder={m.pages.promptTitleRequired}
                />
              </div>
              <div className="field">
                <label htmlFor="pcat">{m.pages.colCategory}</label>
                <input
                  id="pcat"
                  value={promptModal.category}
                  onChange={(e) =>
                    setPromptModal((s) => ({
                      ...s,
                      category: e.target.value,
                    }))
                  }
                  placeholder={m.pages.inspectorOptional}
                  list="prompt-cats"
                />
                <datalist id="prompt-cats">
                  {categories.map((c) => (
                    <option key={c} value={c} />
                  ))}
                </datalist>
              </div>
            </div>
            <div className="field">
              <label htmlFor="pbody">{m.pages.promptBodyLabel}</label>
              <textarea
                id="pbody"
                rows={5}
                value={promptModal.body}
                onChange={(e) =>
                  setPromptModal((s) => ({ ...s, body: e.target.value }))
                }
              />
            </div>
            <div className="modal-actions">
              <button
                type="button"
                className="btn"
                onClick={() => setPromptModal(emptyPromptModal())}
              >
                {m.pages.actionCancel}
              </button>
              <button
                type="button"
                className="btn primary"
                onClick={() => void savePromptModal()}
              >
                {m.pages.actionSave}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {charModal.open ? (
        <div
          className="modal-backdrop"
          role="presentation"
          onClick={() => setCharModal(emptyCharModal())}
        >
          <div
            className="modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="char-modal-title"
            onClick={(e) => e.stopPropagation()}
          >
            <h2 id="char-modal-title">
              {charModal.id ? m.pages.editCharacter : m.pages.newCharacter}
            </h2>
            {charModal.formErr ? (
              <div className="callout error">{charModal.formErr}</div>
            ) : null}
            <div className="field">
              <label htmlFor="cname">{m.pages.colName}</label>
              <input
                id="cname"
                value={charModal.name}
                onChange={(e) =>
                  setCharModal((s) => ({
                    ...s,
                    name: e.target.value,
                    formErr: "",
                  }))
                }
              />
            </div>
            <div className="field">
              <label htmlFor="csys">{m.pages.colSystemPrompt}</label>
              <textarea
                id="csys"
                rows={5}
                value={charModal.systemPrompt}
                onChange={(e) =>
                  setCharModal((s) => ({
                    ...s,
                    systemPrompt: e.target.value,
                  }))
                }
              />
            </div>
            <div className="modal-actions">
              <button
                type="button"
                className="btn"
                onClick={() => setCharModal(emptyCharModal())}
              >
                {m.pages.actionCancel}
              </button>
              <button
                type="button"
                className="btn primary"
                onClick={() => void saveCharModal()}
              >
                {m.pages.actionSave}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </>
  );
}
