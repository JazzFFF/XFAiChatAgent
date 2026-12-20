import { useEffect, useRef } from "react";
import type { Conversation, Folder } from "../../api/conversation";
import type { Tag } from "../../api/tag";

type Props = {
  q: string;
  onQChange: (v: string) => void;
  searchFocusToken?: number;
  folders: Folder[];
  folderFilter: string;
  onFolderFilter: (id: string) => void;
  onNewFolder: () => void;
  onDeleteFolder: (f: Folder) => void;
  onRenameFolder?: (f: Folder) => void;
  tags: Tag[];
  tagFilter: string;
  onTagFilter: (id: string) => void;
  onNewTag: () => void;
  onEditTags: (c: Conversation) => void;
  items: Conversation[];
  selectedId: string;
  onSelect: (id: string) => void;
  onTogglePin: (c: Conversation) => void;
  onRename: (c: Conversation) => void;
  onDelete: (c: Conversation) => void;
  onMoveFolder: (c: Conversation, folderId: string | null) => void;
  busy: boolean;
  total: number;
  labels: {
    search: string;
    allFolders: string;
    newFolder: string;
    allTags: string;
    newTag: string;
    editTags: string;
    emptySearch: string;
    emptyFolder: string;
    moveToFolder: string;
    noFolder: string;
    pin: string;
    rename: string;
    del: string;
    loading: string;
  };
};

export function ConvSidebar({
  q,
  onQChange,
  searchFocusToken = 0,
  folders,
  folderFilter,
  onFolderFilter,
  onNewFolder,
  onDeleteFolder,
  onRenameFolder,
  tags,
  tagFilter,
  onTagFilter,
  onNewTag,
  onEditTags,
  items,
  selectedId,
  onSelect,
  onTogglePin,
  onRename,
  onDelete,
  onMoveFolder,
  busy,
  total,
  labels,
}: Props) {
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (searchFocusToken > 0) {
      searchRef.current?.focus();
      searchRef.current?.select();
    }
  }, [searchFocusToken]);

  const emptyText = q.trim()
    ? labels.emptySearch
    : folderFilter || tagFilter
      ? labels.emptyFolder
      : null;

  return (
    <div className="conv-list">
      <div className="list-tools">
        <div className="search">
          <span aria-hidden>⌕</span>
          <input
            ref={searchRef}
            value={q}
            onChange={(e) => onQChange(e.target.value)}
            placeholder={labels.search}
            aria-label={labels.search}
          />
        </div>
        <div className="field" style={{ marginBottom: 0 }}>
          <select
            value={folderFilter}
            onChange={(e) => onFolderFilter(e.target.value)}
            style={{ maxWidth: "100%" }}
            aria-label={labels.allFolders}
          >
            <option value="">{labels.allFolders}</option>
            {folders.map((f) => (
              <option key={f.id} value={f.id}>
                {f.name}
              </option>
            ))}
          </select>
        </div>
        <div className="field" style={{ marginBottom: 0 }}>
          <select
            value={tagFilter}
            onChange={(e) => onTagFilter(e.target.value)}
            style={{ maxWidth: "100%" }}
            aria-label={labels.allTags}
          >
            <option value="">{labels.allTags}</option>
            {tags.map((t) => (
              <option key={t.id} value={t.id}>
                {t.name}
              </option>
            ))}
          </select>
        </div>
        <div style={{ display: "flex", gap: 6 }}>
          <button type="button" className="btn" style={{ flex: 1 }} onClick={onNewFolder}>
            {labels.newFolder}
          </button>
          <button type="button" className="btn" style={{ flex: 1 }} onClick={onNewTag}>
            {labels.newTag}
          </button>
        </div>
      </div>

      {folders.length > 0 ? (
        <div className="folder-mgmt">
          {folders.map((f) => (
            <div key={f.id} className="folder-row">
              <span className="folder">📁 {f.name}</span>
              <div className="folder-ops">
                {onRenameFolder ? (
                  <button type="button" className="linkish" onClick={() => onRenameFolder(f)}>
                    {labels.rename}
                  </button>
                ) : null}
                <button type="button" className="linkish" onClick={() => onDeleteFolder(f)}>
                  ×
                </button>
              </div>
            </div>
          ))}
        </div>
      ) : null}

      <div className="conv-scroll">
        <div className="folder">{busy ? labels.loading : `${total}`}</div>
        {!busy && items.length === 0 && emptyText ? (
          <p className="empty-hint" style={{ padding: "12px 14px" }}>
            {emptyText}
          </p>
        ) : null}
        {items.map((c) => (
          <div
            key={c.id}
            className={selectedId === c.id ? "conv-item-wrap active" : "conv-item-wrap"}
          >
            <button
              type="button"
              className={selectedId === c.id ? "conv-item active" : "conv-item"}
              onClick={() => onSelect(c.id)}
            >
              <div className="title">
                {c.pinned ? "★ " : ""}
                {c.title}
              </div>
              <div className="meta">
                {c.modelRef?.split("/")[1] ?? "—"}
                {c.folderId
                  ? ` · ${folders.find((f) => f.id === c.folderId)?.name ?? ""}`
                  : ""}
              </div>
              {(c.tags?.length ?? 0) > 0 ? (
                <div className="tag-row">
                  {c.tags!.map((t) => (
                    <span key={t.id} className="tag-chip">
                      {t.name}
                    </span>
                  ))}
                </div>
              ) : null}
            </button>
            <div className="conv-ops">
              <button type="button" onClick={() => onTogglePin(c)}>
                {labels.pin}
              </button>
              <button type="button" onClick={() => onEditTags(c)}>
                {labels.editTags}
              </button>
              <button type="button" onClick={() => onRename(c)}>
                {labels.rename}
              </button>
              <label className="move-label">
                <span className="sr-only">{labels.moveToFolder}</span>
                <select
                  aria-label={labels.moveToFolder}
                  value={c.folderId ?? ""}
                  onChange={(e) =>
                    onMoveFolder(c, e.target.value ? e.target.value : null)
                  }
                  onClick={(e) => e.stopPropagation()}
                >
                  <option value="">{labels.noFolder}</option>
                  {folders.map((f) => (
                    <option key={f.id} value={f.id}>
                      {f.name}
                    </option>
                  ))}
                </select>
              </label>
              <button type="button" onClick={() => onDelete(c)}>
                {labels.del}
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
