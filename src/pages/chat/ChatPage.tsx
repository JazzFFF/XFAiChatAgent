import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";
import { usePrefs } from "../../app/PrefsContext";
import { useChatPinRegister } from "../../app/ChatPinContext";
import { useInflight } from "../../app/InflightContext";
import { useLayoutChrome } from "../../app/LayoutChromeContext";
import { InvokeAppError } from "../../api/client";
import { localizeAppError } from "../../api/localizeError";
import {
  chatStart,
  chatStop,
  conversationSetLeaf,
  messageBranch,
  messageDelete,
  messageList,
  messageResend,
  type Message,
} from "../../api/chat";
import {
  conversationCreate,
  conversationDelete,
  conversationList,
  conversationSetParams,
  conversationUpdate,
  folderCreate,
  folderDelete,
  folderList,
  folderUpdate,
  type ChatParams,
  type Conversation,
  type Folder,
} from "../../api/conversation";
import {
  conversationTagsSet,
  tagList,
  tagUpsert,
  type Tag,
} from "../../api/tag";
import { modelList, type Model } from "../../api/model";
import {
  exportJson,
  exportMarkdown,
  exportMessageMarkdown,
  exportPdf,
} from "../../api/export";
import { importHistory } from "../../api/historyImport";
import { conversationSummarize } from "../../api/summary";
import {
  attachmentAdd,
  attachmentDelete,
  attachmentList,
  type Attachment,
} from "../../api/attachment";
import {
  characterList,
  conversationApplyCharacter,
  promptList,
  promptRender,
  type Character,
  type Prompt,
} from "../../api/prompt";
import { useChatStream } from "../../hooks/useChatStream";
import { ConvSidebar } from "./ConvSidebar";
import { AskWizard } from "./AskWizard";
import { SummaryModal } from "./SummaryModal";
import { MessageList } from "./MessageList";
import { Composer } from "./Composer";
import {
  conversationPluginsGet,
  conversationPluginsSet,
  type ConversationPluginRow,
} from "../../api/plugin";
import { settingsGet } from "../../api/settings";
import { ChatInspector } from "./ChatInspector";
import { ExportMenu } from "./ExportMenu";

type LastRetry =
  | null
  | { kind: "send"; content: string }
  | { kind: "resend"; msgId: string; content: string };

const DEFAULT_TEMP = "0.7";
const DEFAULT_TOP_P = "1";
const DEFAULT_CONTEXT = "8192";

function applyParamsJson(
  paramsJson: string | null | undefined,
  setters: {
    setTemperature: (v: string) => void;
    setTopP: (v: string) => void;
    setTopK: (v: string) => void;
    setFrequencyPenalty: (v: string) => void;
    setPresencePenalty: (v: string) => void;
    setMaxTokens: (v: string) => void;
    setContextWindow: (v: string) => void;
  },
) {
  const reset = () => {
    setters.setTemperature(DEFAULT_TEMP);
    setters.setTopP(DEFAULT_TOP_P);
    setters.setTopK("");
    setters.setFrequencyPenalty("");
    setters.setPresencePenalty("");
    setters.setMaxTokens("");
    setters.setContextWindow(DEFAULT_CONTEXT);
  };
  if (!paramsJson) {
    reset();
    return;
  }
  try {
    const p = JSON.parse(paramsJson) as Record<string, unknown>;
    setters.setTemperature(
      p.temperature != null ? String(p.temperature) : DEFAULT_TEMP,
    );
    setters.setTopP(p.topP != null ? String(p.topP) : DEFAULT_TOP_P);
    setters.setTopK(p.topK != null ? String(p.topK) : "");
    setters.setFrequencyPenalty(
      p.frequencyPenalty != null ? String(p.frequencyPenalty) : "",
    );
    setters.setPresencePenalty(
      p.presencePenalty != null ? String(p.presencePenalty) : "",
    );
    setters.setMaxTokens(p.maxTokens != null ? String(p.maxTokens) : "");
    setters.setContextWindow(
      p.contextWindow != null ? String(p.contextWindow) : DEFAULT_CONTEXT,
    );
  } catch {
    reset();
  }
}

function parseOptionalNumber(v: string): number | undefined {
  const t = v.trim();
  if (!t) return undefined;
  const n = Number(t);
  return Number.isFinite(n) ? n : undefined;
}

export function ChatPage() {
  const { messages: m, locale } = usePrefs();
  const layout = useLayoutChrome();
  const navigate = useNavigate();
  const setPinHandlers = useChatPinRegister();
  const inflight = useInflight();

  const [folders, setFolders] = useState<Folder[]>([]);
  const [items, setItems] = useState<Conversation[]>([]);
  const [models, setModels] = useState<Model[]>([]);
  const [characters, setCharacters] = useState<Character[]>([]);
  const [prompts, setPrompts] = useState<Prompt[]>([]);
  const [characterId, setCharacterId] = useState("");
  const [insertPromptId, setInsertPromptId] = useState("");
  const [total, setTotal] = useState(0);
  const [q, setQ] = useState("");
  const [folderFilter, setFolderFilter] = useState("");
  const [tagFilter, setTagFilter] = useState("");
  const [allTags, setAllTags] = useState<Tag[]>([]);
  const [searchFocusToken, setSearchFocusToken] = useState(0);
  const [selectedId, setSelectedId] = useState(
    () => localStorage.getItem("xfai.lastConversationId") ?? "",
  );
  const [modelRef, setModelRef] = useState("");
  const [draft, setDraft] = useState("");
  const [msgsByConv, setMsgsByConv] = useState<Record<string, Message[]>>({});
  const msgConvRef = useRef(new Map<string, string>());
  const [streamingIds, setStreamingIds] = useState<Set<string>>(new Set());
  const [temperature, setTemperature] = useState(DEFAULT_TEMP);
  const [topP, setTopP] = useState(DEFAULT_TOP_P);
  const [topK, setTopK] = useState("");
  const [frequencyPenalty, setFrequencyPenalty] = useState("");
  const [presencePenalty, setPresencePenalty] = useState("");
  const [maxTokens, setMaxTokens] = useState("");
  const [contextWindow, setContextWindow] = useState(DEFAULT_CONTEXT);
  const [err, setErr] = useState("");
  const [trimHint, setTrimHint] = useState("");
  const [busy, setBusy] = useState(false);
  const [summarizing, setSummarizing] = useState(false);
  const [summaryOpen, setSummaryOpen] = useState(false);
  const [summaryInstruction, setSummaryInstruction] = useState("");
  const [convPlugins, setConvPlugins] = useState<ConversationPluginRow[]>([]);
  const [wizardOpen, setWizardOpen] = useState(false);
  const [pendingAtts, setPendingAtts] = useState<Attachment[]>([]);
  const [withSearch, setWithSearch] = useState(false);
  const [rigorousMode, setRigorousMode] = useState(true);
  const [lastRetry, setLastRetry] = useState<LastRetry>(null);

  const msgs = msgsByConv[selectedId] ?? [];

  const selected = useMemo(
    () => items.find((c) => c.id === selectedId) ?? null,
    [items, selectedId],
  );

  const load = useCallback(async () => {
    setBusy(true);
    setErr("");
    try {
      const [f, page, mods, chars, prs, tgs] = await Promise.all([
        folderList(),
        conversationList({
          q: q.trim() || undefined,
          folderId: folderFilter || undefined,
          tagId: tagFilter || undefined,
          page: 1,
          pageSize: 50,
        }),
        modelList(),
        characterList(),
        promptList(),
        tagList(),
      ]);
      setFolders(f);
      setItems(page.items);
      setTotal(page.total);
      setModels(mods);
      setCharacters(chars);
      setPrompts(prs);
      setAllTags(tgs);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setErr(localizeAppError(e.payload, m).detail);
      } else {
        setErr(String(e));
      }
    } finally {
      setBusy(false);
    }
  }, [q, folderFilter, tagFilter, m]);

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    void (async () => {
      try {
        const v = await settingsGet<boolean>("chat.rigorous_mode");
        if (typeof v === "boolean") setRigorousMode(v);
      } catch {
        /* default on */
      }
    })();
  }, []);

  useEffect(() => {
    if (selectedId) {
      localStorage.setItem("xfai.lastConversationId", selectedId);
    }
  }, [selectedId]);

  /** After list loads: keep last session if still present, else first item (REQ-016). */
  useEffect(() => {
    if (busy) return;
    if (items.length === 0) {
      if (selectedId) setSelectedId("");
      return;
    }
    if (selectedId && items.some((c) => c.id === selectedId)) return;
    const last = localStorage.getItem("xfai.lastConversationId");
    if (last && items.some((c) => c.id === last)) {
      setSelectedId(last);
      return;
    }
    setSelectedId(items[0].id);
  }, [items, busy, selectedId]);

  const loadMessages = useCallback(
    async (convId: string) => {
      if (!convId) return;
      try {
        const list = await messageList(convId);
        setMsgsByConv((prev) => {
          const existing = prev[convId];
          if (existing?.some((msg) => msg.status === "streaming")) {
            return prev;
          }
          return { ...prev, [convId]: list };
        });
      } catch (e) {
        if (e instanceof InvokeAppError) {
          setErr(localizeAppError(e.payload, m).detail);
        } else {
          setErr(String(e));
        }
      }
    },
    [m],
  );

  useEffect(() => {
    void loadMessages(selectedId);
    setTrimHint("");
    void (async () => {
      if (!selectedId) {
        setPendingAtts([]);
        setConvPlugins([]);
        return;
      }
      try {
        const all = await attachmentList(selectedId);
        setPendingAtts(all.filter((a) => !a.messageId));
      } catch {
        setPendingAtts([]);
      }
      try {
        setConvPlugins(await conversationPluginsGet(selectedId));
      } catch {
        setConvPlugins([]);
      }
    })();
    const conv = items.find((c) => c.id === selectedId);
    if (conv?.modelRef) {
      setModelRef(conv.modelRef);
    } else {
      const def = localStorage.getItem("xfai.defaultModelRef");
      if (def) setModelRef(def);
      else setModelRef("");
    }
    setCharacterId(conv?.characterId ?? "");
    setSummaryInstruction(conv?.summaryInstruction ?? "");
    applyParamsJson(conv?.paramsJson, {
      setTemperature,
      setTopP,
      setTopK,
      setFrequencyPenalty,
      setPresencePenalty,
      setMaxTokens,
      setContextWindow,
    });
  }, [selectedId, loadMessages, items]);

  async function onPluginOverride(pluginId: string, enabled: boolean | null) {
    if (!selectedId) return;
    try {
      const rows = await conversationPluginsSet(selectedId, [
        { pluginId, enabled },
      ]);
      setConvPlugins(rows);
    } catch (e) {
      if (e instanceof InvokeAppError) {
        setErr(localizeAppError(e.payload, m).detail);
      } else {
        setErr(String(e));
      }
    }
  }

  useChatStream({
    onChunk: ({ msgId, delta }) => {
      const convId = msgConvRef.current.get(msgId);
      if (!convId) return;
      setMsgsByConv((prev) => {
        const list = prev[convId] ?? [];
        return {
          ...prev,
          [convId]: list.map((msg) =>
            msg.id === msgId ? { ...msg, content: msg.content + delta } : msg,
          ),
        };
      });
    },
    onDone: ({ msgId }) => {
      inflight.end(msgId);
      setStreamingIds((prev) => {
        const next = new Set(prev);
        next.delete(msgId);
        return next;
      });
      const convId = msgConvRef.current.get(msgId);
      if (!convId) return;
      setMsgsByConv((prev) => {
        const list = prev[convId] ?? [];
        return {
          ...prev,
          [convId]: list.map((msg) =>
            msg.id === msgId && msg.status === "streaming"
              ? { ...msg, status: "complete" }
              : msg,
          ),
        };
      });
    },
    onError: ({ msgId, message }) => {
      inflight.end(msgId);
      setStreamingIds((prev) => {
        const next = new Set(prev);
        next.delete(msgId);
        return next;
      });
      setErr(message);
      const convId = msgConvRef.current.get(msgId);
      if (!convId) return;
      setMsgsByConv((prev) => {
        const list = prev[convId] ?? [];
        return {
          ...prev,
          [convId]: list.map((msg) =>
            msg.id === msgId ? { ...msg, status: "error" } : msg,
          ),
        };
      });
    },
    onTrim: ({ conversationId }) => {
      if (conversationId === selectedId) {
        setTrimHint(m.pages.contextTrimmed);
      }
    },
  });

  function catchErr(e: unknown) {
    if (e instanceof InvokeAppError) {
      setErr(localizeAppError(e.payload, m).detail);
    } else {
      setErr(String(e));
    }
  }

  const onNewChat = useCallback(async () => {
    try {
      const c = await conversationCreate({
        title: "New chat",
        folderId: folderFilter || null,
      });
      await load();
      setSelectedId(c.id);
    } catch (e) {
      catchErr(e);
    }
  }, [folderFilter, load, m]);

  const onExportMd = useCallback(async () => {
    if (!selectedId) {
      setErr("Select a conversation first");
      return;
    }
    try {
      const r = await exportMarkdown(selectedId);
      window.alert(`Exported: ${r.path}`);
    } catch (e) {
      if (e instanceof InvokeAppError && e.payload.code === "CANCELLED") return;
      catchErr(e);
    }
  }, [selectedId, m]);

  const onImportHistory = useCallback(async () => {
    try {
      const r = await importHistory();
      await load();
      if (r.firstConversationId) setSelectedId(r.firstConversationId);
      setErr("");
      const formatLabel =
        r.detectedFormat === "chatgpt"
          ? "ChatGPT"
          : r.detectedFormat === "claude"
            ? "Claude"
            : r.detectedFormat === "xfai-chat-v1" ||
                r.detectedFormat === "xfai-history-v1"
              ? "XFAi"
              : r.detectedFormat;
      window.alert(
        `${m.pages.importHistoryDone
          .replace("{format}", formatLabel)
          .replace("{n}", String(r.imported))}` +
          (r.skipped ? ` · ${m.pages.importHistorySkipped.replace("{n}", String(r.skipped))}` : "") +
          (r.titles.length ? `\n${r.titles.slice(0, 5).join(" · ")}` : ""),
      );
    } catch (e) {
      if (e instanceof InvokeAppError && e.payload.code === "CANCELLED") return;
      catchErr(e);
    }
  }, [load, m]);

  const onStopAll = useCallback(async () => {
    await inflight.stopAll();
    setStreamingIds(new Set());
  }, [inflight]);

  useEffect(() => {
    setPinHandlers({
      newChat: () => void onNewChat(),
      stopAll: () => void onStopAll(),
      exportMd: () => void onExportMd(),
      importConv: () => void onImportHistory(),
      focusSearch: () => setSearchFocusToken((t) => t + 1),
      canExport: Boolean(selectedId),
      canStop: streamingIds.size > 0 || inflight.inflightCount > 0,
    });
    return () => setPinHandlers(null);
  }, [
    setPinHandlers,
    onNewChat,
    onStopAll,
    onExportMd,
    onImportHistory,
    selectedId,
    streamingIds,
    inflight.inflightCount,
  ]);

  async function onExportJson() {
    if (!selectedId) {
      setErr("Select a conversation first");
      return;
    }
    try {
      const r = await exportJson(selectedId);
      window.alert(`Exported: ${r.path}`);
    } catch (e) {
      if (e instanceof InvokeAppError && e.payload.code === "CANCELLED") return;
      catchErr(e);
    }
  }

  async function onExportPdf() {
    if (!selectedId) {
      setErr("Select a conversation first");
      return;
    }
    try {
      const r = await exportPdf(selectedId);
      window.alert(`${m.pages.exportPdfHint}\n\n${r.path}`);
    } catch (e) {
      if (e instanceof InvokeAppError && e.payload.code === "CANCELLED") return;
      catchErr(e);
    }
  }

  async function onSummarize() {
    if (!selectedId) return;
    setSummarizing(true);
    setErr("");
    try {
      const r = await conversationSummarize(
        selectedId,
        modelRef.trim() || undefined,
        summaryInstruction,
        locale,
      );
      setItems((prev) =>
        prev.map((c) =>
          c.id === selectedId
            ? {
                ...c,
                summary: r.summary,
                summaryInstruction: r.summaryInstruction ?? null,
              }
            : c,
        ),
      );
    } catch (e) {
      catchErr(e);
    } finally {
      setSummarizing(false);
    }
  }

  async function persistSummaryInstruction(next: string) {
    if (!selectedId) return;
    const trimmed = next.trim();
    const prev = (selected?.summaryInstruction ?? "").trim();
    if (trimmed === prev) return;
    try {
      const updated = await conversationUpdate({
        id: selectedId,
        summaryInstruction: trimmed || null,
      });
      setItems((prevItems) =>
        prevItems.map((c) =>
          c.id === selectedId
            ? {
                ...c,
                summaryInstruction: updated.summaryInstruction ?? null,
              }
            : c,
        ),
      );
    } catch (e) {
      catchErr(e);
    }
  }

  async function onCloseSummaryModal() {
    await persistSummaryInstruction(summaryInstruction);
    setSummaryOpen(false);
  }

  async function onExportMessage(msg: Message) {
    try {
      const r = await exportMessageMarkdown(msg.id);
      window.alert(`Exported: ${r.path}`);
    } catch (e) {
      if (e instanceof InvokeAppError && e.payload.code === "CANCELLED") return;
      catchErr(e);
    }
  }

  async function onNewFolder() {
    const name = window.prompt("Folder name");
    if (!name?.trim()) return;
    try {
      await folderCreate({ name: name.trim() });
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onRenameFolder(f: Folder) {
    const name = window.prompt("Folder name", f.name);
    if (!name?.trim()) return;
    try {
      await folderUpdate({ id: f.id, name: name.trim() });
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onRename(c: Conversation) {
    const title = window.prompt("Title", c.title);
    if (!title?.trim()) return;
    try {
      await conversationUpdate({ id: c.id, title: title.trim() });
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onTogglePin(c: Conversation) {
    try {
      await conversationUpdate({ id: c.id, pinned: !c.pinned });
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onDelete(c: Conversation) {
    if (!window.confirm(`Delete “${c.title}”?`)) return;
    try {
      await conversationDelete(c.id);
      if (selectedId === c.id) setSelectedId("");
      setMsgsByConv((prev) => {
        const next = { ...prev };
        delete next[c.id];
        return next;
      });
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onDeleteFolder(f: Folder) {
    if (!window.confirm(`Delete folder “${f.name}”? (chats stay)`)) return;
    try {
      await folderDelete(f.id);
      if (folderFilter === f.id) setFolderFilter("");
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onNewTag() {
    const name = window.prompt(m.pages.newTagPrompt, "");
    if (name == null || !name.trim()) return;
    try {
      await tagUpsert({ name: name.trim() });
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onEditTags(c: Conversation) {
    if (allTags.length === 0) {
      setErr(m.pages.noTagsYet);
      return;
    }
    const current = new Set((c.tags ?? []).map((t) => t.id));
    const lines = allTags
      .map((t, i) => `${i + 1}. [${current.has(t.id) ? "x" : " "}] ${t.name}`)
      .join("\n");
    const raw = window.prompt(
      `${m.pages.editTagsHint}\n\n${lines}`,
      (c.tags ?? []).map((t) => t.name).join(", "),
    );
    if (raw == null) return;
    const wanted = new Set(
      raw
        .split(/[,，]/)
        .map((s) => s.trim().toLowerCase())
        .filter(Boolean),
    );
    const ids = allTags.filter((t) => wanted.has(t.name.toLowerCase())).map((t) => t.id);
    // auto-create missing names
    for (const name of wanted) {
      if (!allTags.some((t) => t.name.toLowerCase() === name)) {
        try {
          const created = await tagUpsert({ name });
          ids.push(created.id);
        } catch {
          /* ignore dup */
        }
      }
    }
    try {
      await conversationTagsSet(c.id, ids);
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onSaveParams() {
    if (!selectedId) {
      setErr("Select a conversation first");
      return;
    }
    const params: ChatParams = {};
    const temp = parseOptionalNumber(temperature);
    const tp = parseOptionalNumber(topP);
    const tk = parseOptionalNumber(topK);
    const freq = parseOptionalNumber(frequencyPenalty);
    const pres = parseOptionalNumber(presencePenalty);
    const max = parseOptionalNumber(maxTokens);
    const ctx = parseOptionalNumber(contextWindow);
    if (temp !== undefined) params.temperature = temp;
    if (tp !== undefined) params.topP = tp;
    if (tk !== undefined) params.topK = tk;
    if (freq !== undefined) params.frequencyPenalty = freq;
    if (pres !== undefined) params.presencePenalty = pres;
    if (max !== undefined) params.maxTokens = max;
    if (ctx !== undefined) params.contextWindow = ctx;
    try {
      await conversationSetParams(selectedId, params);
      setErr("");
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onModelRefChange(v: string) {
    setModelRef(v);
    if (selectedId && v) {
      try {
        await conversationUpdate({ id: selectedId, modelRef: v });
      } catch (e) {
        catchErr(e);
      }
    }
    localStorage.setItem("xfai.defaultModelRef", v);
  }

  async function onSend(contentOverride?: string) {
    if (!selectedId) return;
    const content = (contentOverride ?? draft).trim();
    if (!content) return;
    if (!modelRef) {
      setErr(m.pages.needModel);
      navigate("/models");
      return;
    }
    if (!contentOverride) setDraft("");
    setErr("");
    setTrimHint("");
    try {
      const { userMsgId, assistantMsgId } = await chatStart({
        conversationId: selectedId,
        content,
        modelRef,
        withSearch,
      });
      setLastRetry(null);
      msgConvRef.current.set(assistantMsgId, selectedId);
      inflight.begin(assistantMsgId);
      setStreamingIds((prev) => new Set(prev).add(assistantMsgId));
      setPendingAtts([]);
      const now = String(Math.floor(Date.now() / 1000));
      const convId = selectedId;
      const leafParent = (prevMsgs: Message[]) =>
        prevMsgs.length ? prevMsgs[prevMsgs.length - 1]!.id : null;
      setMsgsByConv((prev) => {
        const existing = prev[convId] ?? [];
        return {
          ...prev,
          [convId]: [
            ...existing,
            {
              id: userMsgId,
              conversationId: convId,
              role: "user",
              content,
              parentId: leafParent(existing),
              status: "complete",
              errorJson: null,
              createdAt: now,
            },
            {
              id: assistantMsgId,
              conversationId: convId,
              role: "assistant",
              content: "",
              parentId: userMsgId,
              status: "streaming",
              errorJson: null,
              createdAt: now,
            },
          ],
        };
      });
    } catch (e) {
      setLastRetry({ kind: "send", content });
      catchErr(e);
    }
  }

  async function onStop(msgId: string) {
    try {
      await chatStop(msgId);
      inflight.end(msgId);
      setStreamingIds((prev) => {
        const next = new Set(prev);
        next.delete(msgId);
        return next;
      });
    } catch (e) {
      catchErr(e);
    }
  }

  async function onApplyCharacter() {
    if (!selectedId) return;
    try {
      await conversationApplyCharacter(selectedId, characterId || null);
      setErr("");
      await load();
    } catch (e) {
      catchErr(e);
    }
  }

  async function onInsertPrompt() {
    if (!insertPromptId) {
      setErr(m.pages.insertPromptHint);
      return;
    }
    const p = prompts.find((x) => x.id === insertPromptId);
    if (!p) return;
    const values: Record<string, string> = {};
    for (const v of p.variables) {
      const filled = window.prompt(`Value for {{${v}}}`, "");
      if (filled == null) return;
      values[v] = filled;
    }
    try {
      const r = await promptRender(p.id, values);
      setDraft((d) => (d ? `${d}\n\n${r.body}` : r.body));
      const rec = p.recommendedCharacterId;
      if (rec && characters.some((c) => c.id === rec) && selectedId) {
        setCharacterId(rec);
        await conversationApplyCharacter(selectedId, rec);
      }
      setErr("");
    } catch (e) {
      catchErr(e);
    }
  }

  async function onCopy(msg: Message) {
    try {
      await navigator.clipboard.writeText(msg.content);
    } catch {
      setErr("Clipboard copy failed");
    }
  }

  async function onDeleteMsg(msg: Message) {
    const extra =
      msg.role === "user" ? " (will also delete later messages)" : "";
    if (!window.confirm(`Delete this ${msg.role} message?${extra}`)) return;
    try {
      await messageDelete(msg.id);
      await loadMessages(selectedId);
    } catch (e) {
      catchErr(e);
    }
  }

  async function onEditResend(msg: Message, contentOverride?: string) {
    if (msg.role !== "user") return;
    let content = contentOverride;
    if (content == null) {
      const next = window.prompt("Edit & resend", msg.content);
      if (next == null) return;
      content = next.trim();
    }
    if (!content) return;
    const convId = msg.conversationId || selectedId;
    setErr("");
    setTrimHint("");
    try {
      const { userMsgId, assistantMsgId } = await messageResend({
        id: msg.id,
        content,
        modelRef: modelRef || undefined,
      });
      setLastRetry(null);
      msgConvRef.current.set(assistantMsgId, convId);
      inflight.begin(assistantMsgId);
      setStreamingIds((prev) => new Set(prev).add(assistantMsgId));
      const list = await messageList(convId);
      const withoutStreamingTail = list.filter((x) => x.id !== assistantMsgId);
      const now = String(Math.floor(Date.now() / 1000));
      setMsgsByConv((prev) => ({
        ...prev,
        [convId]: [
          ...withoutStreamingTail.map((x) =>
            x.id === userMsgId ? { ...x, content } : x,
          ),
          {
            id: assistantMsgId,
            conversationId: convId,
            role: "assistant",
            content: "",
            parentId: userMsgId,
            status: "streaming",
            errorJson: null,
            createdAt: now,
          },
        ],
      }));
    } catch (e) {
      setLastRetry({ kind: "resend", msgId: msg.id, content });
      catchErr(e);
      await loadMessages(convId);
    }
  }

  async function onWizardSubmit(composed: string, title: string) {
    setWizardOpen(false);
    try {
      const c = await conversationCreate({
        title: title.slice(0, 80),
        folderId: folderFilter || undefined,
      });
      if (modelRef) {
        await conversationUpdate({ id: c.id, modelRef });
      }
      await load();
      setSelectedId(c.id);
      setErr("");
      const { userMsgId, assistantMsgId } = await chatStart({
        conversationId: c.id,
        content: composed,
        modelRef: modelRef || undefined,
      });
      msgConvRef.current.set(assistantMsgId, c.id);
      inflight.begin(assistantMsgId);
      setStreamingIds((prev) => new Set(prev).add(assistantMsgId));
      const now = String(Math.floor(Date.now() / 1000));
      setMsgsByConv((prev) => ({
        ...prev,
        [c.id]: [
          {
            id: userMsgId,
            conversationId: c.id,
            role: "user",
            content: composed,
            parentId: null,
            status: "complete",
            errorJson: null,
            createdAt: now,
          },
          {
            id: assistantMsgId,
            conversationId: c.id,
            role: "assistant",
            content: "",
            parentId: userMsgId,
            status: "streaming",
            errorJson: null,
            createdAt: now,
          },
        ],
      }));
    } catch (e) {
      catchErr(e);
    }
  }

  async function onBranch(msg: Message) {
    const content = window.prompt(m.pages.branchPrompt, "")?.trim();
    if (!content) return;
    const convId = msg.conversationId || selectedId;
    if (!convId) return;
    setErr("");
    try {
      const { userMsgId, assistantMsgId } = await messageBranch({
        messageId: msg.id,
        content,
        modelRef: modelRef || undefined,
      });
      msgConvRef.current.set(assistantMsgId, convId);
      inflight.begin(assistantMsgId);
      setStreamingIds((prev) => new Set(prev).add(assistantMsgId));
      const list = await messageList(convId);
      const withoutStreamingTail = list.filter((x) => x.id !== assistantMsgId);
      const now = String(Math.floor(Date.now() / 1000));
      setMsgsByConv((prev) => ({
        ...prev,
        [convId]: [
          ...withoutStreamingTail,
          {
            id: assistantMsgId,
            conversationId: convId,
            role: "assistant",
            content: "",
            parentId: userMsgId,
            status: "streaming",
            errorJson: null,
            createdAt: now,
          },
        ],
      }));
    } catch (e) {
      catchErr(e);
      await loadMessages(convId);
    }
  }

  async function onSwitchSibling(siblingId: string) {
    if (!selectedId) return;
    try {
      await conversationSetLeaf(selectedId, siblingId);
      await loadMessages(selectedId);
    } catch (e) {
      catchErr(e);
    }
  }

  async function onRetry() {
    if (!lastRetry) return;
    if (lastRetry.kind === "send") {
      await onSend(lastRetry.content);
      return;
    }
    const list = msgsByConv[selectedId] ?? [];
    const msg =
      list.find((x) => x.id === lastRetry.msgId) ??
      ({
        id: lastRetry.msgId,
        conversationId: selectedId,
        role: "user",
        content: lastRetry.content,
        parentId: null,
        status: "complete",
        errorJson: null,
        createdAt: "0",
      } satisfies Message);
    await onEditResend(msg, lastRetry.content);
  }

  return (
    <div
      className={`chat-layout${layout.listCollapsed ? " list-collapsed" : ""}${layout.inspectorCollapsed ? " inspector-collapsed" : ""}`}
    >
      {layout.listCollapsed ? (
        <div className="layout-rail">
          <button
            type="button"
            className="layout-rail-btn"
            onClick={layout.toggleList}
            title={m.layout.expandList}
            aria-label={m.layout.expandList}
          >
            »
          </button>
        </div>
      ) : (
        <ConvSidebar
          q={q}
          onQChange={setQ}
          searchFocusToken={searchFocusToken}
          folders={folders}
          folderFilter={folderFilter}
          onFolderFilter={setFolderFilter}
          onNewFolder={() => void onNewFolder()}
          onDeleteFolder={(f) => void onDeleteFolder(f)}
          onRenameFolder={(f) => void onRenameFolder(f)}
          tags={allTags}
          tagFilter={tagFilter}
          onTagFilter={setTagFilter}
          onNewTag={() => void onNewTag()}
          onEditTags={(c) => void onEditTags(c)}
          items={items}
          selectedId={selectedId}
          onSelect={setSelectedId}
          onTogglePin={(c) => void onTogglePin(c)}
          onRename={(c) => void onRename(c)}
          onDelete={(c) => void onDelete(c)}
          onMoveFolder={(c, folderId) =>
            void conversationUpdate({ id: c.id, folderId }).then(() => load())
          }
          busy={busy}
          total={total}
          labels={{
            search: m.pages.searchChats,
            allFolders: m.pages.allFolders,
            newFolder: m.pages.newFolder,
            allTags: m.pages.allTags,
            newTag: m.pages.newTag,
            editTags: m.pages.editTags,
            emptySearch: m.pages.emptySearch,
            emptyFolder: m.pages.emptyFolder,
            moveToFolder: m.pages.moveToFolder,
            noFolder: m.pages.noFolder,
            pin: m.pages.pin,
            rename: m.pages.rename,
            del: m.pages.del,
            loading: m.pages.loading,
          }}
        />
      )}

      <div className="chat-pane">
        <div className="chat-top">
          <strong style={{ flex: 1 }}>
            {selected?.title ?? m.pages.chatTitle}
          </strong>
          {modelRef ? <span className="chip">{modelRef.split("/")[1]}</span> : null}
          <button
            type="button"
            className="btn"
            onClick={() => setWizardOpen(true)}
          >
            {m.pages.askWizard}
          </button>
          <button
            type="button"
            className="btn"
            disabled={!selectedId}
            onClick={() => setSummaryOpen(true)}
          >
            {m.pages.summaryTitle}
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => void onImportHistory()}
            title={m.pages.importHistoryHint}
          >
            {m.pages.importHistory}
          </button>
          <ExportMenu
            disabled={!selectedId}
            onExportMd={() => void onExportMd()}
            onExportJson={() => void onExportJson()}
            onExportPdf={() => void onExportPdf()}
            labels={{
              trigger: `${m.pages.exportLabel} ▾`,
              md: m.pages.exportMdOpt,
              json: m.pages.exportJsonOpt,
              pdf: m.pages.exportPdfOpt,
            }}
          />
          <button
            type="button"
            className="btn primary"
            onClick={() => void onNewChat()}
          >
            {m.pages.newChatBtn}
          </button>
        </div>

        {err ? (
          <div className="callout error chat-err">
            <span>{err}</span>
            {lastRetry ? (
              <button
                type="button"
                className="btn"
                style={{ marginLeft: 8 }}
                onClick={() => void onRetry()}
              >
                {m.pages.retry}
              </button>
            ) : null}
          </div>
        ) : null}
        {trimHint ? <div className="callout chat-err">{trimHint}</div> : null}

        {selectedId ? (
          <>
            <MessageList
              messages={msgs}
              streamingIds={streamingIds}
              onCopy={(msg) => void onCopy(msg)}
              onEditResend={(msg) => void onEditResend(msg)}
              onDelete={(msg) => void onDeleteMsg(msg)}
              onStop={(id) => void onStop(id)}
              onExport={(msg) => void onExportMessage(msg)}
              onBranch={(msg) => void onBranch(msg)}
              onSwitchSibling={(id) => void onSwitchSibling(id)}
              emptyHint={m.pages.placeholder}
              labels={{
                branch: m.pages.branchBtn,
                prev: "←",
                next: "→",
                speak: m.pages.speakBtn,
              }}
            />
            <Composer
              draft={draft}
              onDraftChange={setDraft}
              onSend={() => void onSend()}
              onStopAll={() => void onStopAll()}
              canStop={streamingIds.size > 0}
              disabled={!selectedId}
              prompts={prompts}
              insertPromptId={insertPromptId}
              onInsertPromptId={setInsertPromptId}
              onInsertPrompt={() => void onInsertPrompt()}
              characters={characters}
              characterId={characterId}
              onCharacterId={setCharacterId}
              onApplyCharacter={() => void onApplyCharacter()}
              pendingAttachments={pendingAtts}
              attachLabel={m.pages.attachBtn}
              withSearch={withSearch}
              onWithSearch={setWithSearch}
              searchLabel={m.pages.searchWeb}
              promptPickLabel={m.pages.promptPick}
              promptInsertLabel={m.pages.promptInsert}
              characterPickLabel={m.pages.characterPick}
              characterApplyLabel={m.pages.characterApply}
              sendLabel={m.pages.sendBtn}
              stopLabel={m.pages.stopBtn}
              rigorousHint={
                rigorousMode
                  ? withSearch
                    ? m.pages.rigorousChatHint
                    : `${m.pages.rigorousChatHint} · ${m.pages.rigorousSearchHint}`
                  : null
              }
              voiceLabels={{
                start: m.pages.voiceStart,
                stop: m.pages.voiceStop,
                working: m.pages.voiceWorking,
              }}
              onVoiceError={(msg) => setErr(msg)}
              onAttach={() => {
                if (!selectedId) return;
                void (async () => {
                  try {
                    const a = await attachmentAdd(selectedId);
                    setPendingAtts((prev) => [...prev, a]);
                  } catch (e) {
                    if (
                      e instanceof InvokeAppError &&
                      e.payload.code === "CANCELLED"
                    )
                      return;
                    catchErr(e);
                  }
                })();
              }}
              onRemoveAttachment={(id) => {
                void (async () => {
                  try {
                    await attachmentDelete(id);
                    setPendingAtts((prev) => prev.filter((x) => x.id !== id));
                  } catch (e) {
                    catchErr(e);
                  }
                })();
              }}
            />
          </>
        ) : (
          <div className="messages">
            <p className="empty-hint">{m.pages.chatSub}</p>
          </div>
        )}
      </div>

      {layout.inspectorCollapsed ? (
        <div className="layout-rail">
          <button
            type="button"
            className="layout-rail-btn"
            onClick={layout.toggleInspector}
            title={m.layout.expandInspector}
            aria-label={m.layout.expandInspector}
          >
            «
          </button>
        </div>
      ) : (
        <ChatInspector
          modelRef={modelRef}
          onModelRef={(v) => void onModelRefChange(v)}
          models={models}
          temperature={temperature}
          onTemperature={setTemperature}
          topP={topP}
          onTopP={setTopP}
          topK={topK}
          onTopK={setTopK}
          frequencyPenalty={frequencyPenalty}
          onFrequencyPenalty={setFrequencyPenalty}
          presencePenalty={presencePenalty}
          onPresencePenalty={setPresencePenalty}
          maxTokens={maxTokens}
          onMaxTokens={setMaxTokens}
          contextWindow={contextWindow}
          onContextWindow={setContextWindow}
          onSaveParams={() => void onSaveParams()}
          disabled={!selectedId}
          saveLabel={m.pages.saveParams}
          pluginsTitle={m.pages.convPluginsTitle}
          pluginsHint={m.pages.convPluginsHint}
          pluginsInherit={m.pages.convPluginsInherit}
          pluginsForceOn={m.pages.convPluginsOn}
          pluginsForceOff={m.pages.convPluginsOff}
          conversationPlugins={convPlugins}
          onPluginOverride={(id, en) => void onPluginOverride(id, en)}
        />
      )}

      <SummaryModal
        open={summaryOpen}
        onClose={() => void onCloseSummaryModal()}
        instruction={summaryInstruction}
        onInstructionChange={setSummaryInstruction}
        summary={selected?.summary ?? null}
        summarizing={summarizing}
        onSummarize={() => void onSummarize()}
        disabled={!selectedId}
        labels={{
          title: m.pages.summaryTitle,
          instructionLabel: m.pages.summaryInstructionLabel,
          instructionPlaceholder: m.pages.summaryInstructionPlaceholder,
          instructionHint: m.pages.summaryInstructionHint,
          summarize: m.pages.summarizeBtn,
          summarizing: m.pages.summarizing,
          empty: m.pages.summaryEmpty,
          copy: m.pages.summaryCopy,
          copied: m.pages.summaryCopied,
          close: m.pages.wizardCancel,
        }}
      />

      <AskWizard
        open={wizardOpen}
        onClose={() => setWizardOpen(false)}
        onSubmit={(composed, title) => void onWizardSubmit(composed, title)}
        labels={{
          title: m.pages.wizardTitle,
          pick: m.pages.wizardPick,
          next: m.pages.wizardNext,
          back: m.pages.wizardBack,
          start: m.pages.wizardStart,
          cancel: m.pages.wizardCancel,
        }}
      />
    </div>
  );
}
