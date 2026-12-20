import { useMemo, useState, type ReactNode } from "react";
import { usePrefs } from "../app/PrefsContext";

export type DataColumn<T> = {
  id: string;
  header: string;
  sortable?: boolean;
  className?: string;
  render: (row: T) => ReactNode;
  sortValue?: (row: T) => string | number;
};

type ViewMode = "table" | "card";
type SortDir = "asc" | "desc";

export type DataTableProps<T> = {
  rows: T[];
  getRowId: (row: T) => string;
  columns: DataColumn<T>[];
  searchPlaceholder?: string;
  searchFilter: (row: T, query: string) => boolean;
  pageSizeOptions?: number[];
  defaultPageSize?: number;
  onBatchDelete?: (ids: string[]) => void | Promise<void>;
  renderCard?: (row: T) => ReactNode;
  emptyText?: string;
  toolbarExtra?: ReactNode;
  batchExtra?: ReactNode;
};

export function DataTable<T>({
  rows,
  getRowId,
  columns,
  searchPlaceholder,
  searchFilter,
  pageSizeOptions = [10, 20, 50],
  defaultPageSize = 10,
  onBatchDelete,
  renderCard,
  emptyText,
  toolbarExtra,
  batchExtra,
}: DataTableProps<T>) {
  const { messages: m } = usePrefs();
  const searchPh = searchPlaceholder ?? m.table.search;
  const empty = emptyText ?? m.table.empty;

  const [query, setQuery] = useState("");
  const [view, setView] = useState<ViewMode>("table");
  const [sortId, setSortId] = useState<string | null>(null);
  const [sortDir, setSortDir] = useState<SortDir>("asc");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(defaultPageSize);
  const [selected, setSelected] = useState<Set<string>>(new Set());

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return rows;
    return rows.filter((r) => searchFilter(r, q));
  }, [rows, query, searchFilter]);

  const sorted = useMemo(() => {
    if (!sortId) return filtered;
    const col = columns.find((c) => c.id === sortId);
    if (!col?.sortValue) return filtered;
    const copy = [...filtered];
    copy.sort((a, b) => {
      const av = col.sortValue!(a);
      const bv = col.sortValue!(b);
      const cmp =
        typeof av === "number" && typeof bv === "number"
          ? av - bv
          : String(av).localeCompare(String(bv), undefined, {
              sensitivity: "base",
            });
      return sortDir === "asc" ? cmp : -cmp;
    });
    return copy;
  }, [filtered, sortId, sortDir, columns]);

  const total = sorted.length;
  const pageCount = Math.max(1, Math.ceil(total / pageSize));
  const safePage = Math.min(page, pageCount);
  const pageRows = sorted.slice((safePage - 1) * pageSize, safePage * pageSize);

  function toggleSort(colId: string) {
    if (sortId === colId) {
      setSortDir((d) => (d === "asc" ? "desc" : "asc"));
    } else {
      setSortId(colId);
      setSortDir("asc");
    }
  }

  function toggleOne(id: string) {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function toggleAllPage() {
    const ids = pageRows.map(getRowId);
    const allOn = ids.every((id) => selected.has(id));
    setSelected((prev) => {
      const next = new Set(prev);
      if (allOn) ids.forEach((id) => next.delete(id));
      else ids.forEach((id) => next.add(id));
      return next;
    });
  }

  async function runBatchDelete() {
    if (!onBatchDelete || selected.size === 0) return;
    if (
      !window.confirm(
        m.table.deleteConfirm.replace("{n}", String(selected.size)),
      )
    )
      return;
    const ids = [...selected];
    await onBatchDelete(ids);
    setSelected(new Set());
  }

  const pageButtons = useMemo(() => {
    const buttons: number[] = [];
    const maxShow = 5;
    let start = Math.max(1, safePage - 2);
    const end = Math.min(pageCount, start + maxShow - 1);
    start = Math.max(1, end - maxShow + 1);
    for (let i = start; i <= end; i++) buttons.push(i);
    return buttons;
  }, [safePage, pageCount]);

  const totalLabel = m.table.total.replace("{n}", String(total));

  return (
    <div className="data-table">
      <div className="toolbar">
        <div className="search">
          <span aria-hidden>⌕</span>
          <input
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setPage(1);
            }}
            placeholder={searchPh}
            aria-label={m.table.search}
          />
        </div>
        {toolbarExtra}
        {renderCard ? (
          <div className="view-toggle" role="group" aria-label={m.table.viewTable}>
            <button
              type="button"
              className={view === "table" ? "active" : undefined}
              onClick={() => setView("table")}
            >
              {m.table.viewTable}
            </button>
            <button
              type="button"
              className={view === "card" ? "active" : undefined}
              onClick={() => setView("card")}
            >
              {m.table.viewCards}
            </button>
          </div>
        ) : null}
      </div>

      {view === "table" || !renderCard ? (
        <div className="table-wrap">
          {selected.size > 0 ? (
            <div className="batch-bar">
              <label>
                <input
                  type="checkbox"
                  checked={
                    pageRows.length > 0 &&
                    pageRows.every((r) => selected.has(getRowId(r)))
                  }
                  onChange={toggleAllPage}
                />{" "}
                {m.table.selected} {selected.size}
              </label>
              {onBatchDelete ? (
                <button type="button" className="btn danger" onClick={() => void runBatchDelete()}>
                  {m.table.deleteSelected}
                </button>
              ) : null}
              {batchExtra}
            </div>
          ) : null}

          <table className="data">
            <thead>
              <tr>
                <th style={{ width: 36 }}>
                  <input
                    type="checkbox"
                    aria-label={m.table.selected}
                    checked={
                      pageRows.length > 0 &&
                      pageRows.every((r) => selected.has(getRowId(r)))
                    }
                    onChange={toggleAllPage}
                  />
                </th>
                <th className="num">#</th>
                {columns.map((col) => (
                  <th
                    key={col.id}
                    className={[
                      col.className,
                      col.sortable ? "sortable" : "",
                      sortId === col.id ? "sorted" : "",
                    ]
                      .filter(Boolean)
                      .join(" ")}
                    onClick={
                      col.sortable
                        ? () => toggleSort(col.id)
                        : undefined
                    }
                    style={col.sortable ? { cursor: "pointer" } : undefined}
                  >
                    {col.header}
                    {sortId === col.id ? (sortDir === "asc" ? " ↑" : " ↓") : null}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {pageRows.length === 0 ? (
                <tr>
                  <td colSpan={columns.length + 2} style={{ padding: 24, textAlign: "center" }}>
                    {empty}
                  </td>
                </tr>
              ) : (
                pageRows.map((row, i) => {
                  const id = getRowId(row);
                  const n = (safePage - 1) * pageSize + i + 1;
                  return (
                    <tr key={id}>
                      <td>
                        <input
                          type="checkbox"
                          checked={selected.has(id)}
                          onChange={() => toggleOne(id)}
                          aria-label={`${m.table.selected} ${n}`}
                        />
                      </td>
                      <td className="num">{n}</td>
                      {columns.map((col) => (
                        <td key={col.id} className={col.className}>
                          {col.render(row)}
                        </td>
                      ))}
                    </tr>
                  );
                })
              )}
            </tbody>
          </table>

          <div className="pagination">
            <span>
              {totalLabel} ·{" "}
              <label>
                {m.table.perPage}{" "}
                <select
                  value={pageSize}
                  onChange={(e) => {
                    setPageSize(Number(e.target.value));
                    setPage(1);
                  }}
                >
                  {pageSizeOptions.map((n) => (
                    <option key={n} value={n}>
                      {n}
                    </option>
                  ))}
                </select>
              </label>
            </span>
            <div className="pages">
              <button
                type="button"
                disabled={safePage <= 1}
                onClick={() => setPage((p) => Math.max(1, p - 1))}
                aria-label="‹"
              >
                ‹
              </button>
              {pageButtons.map((n) => (
                <button
                  key={n}
                  type="button"
                  className={n === safePage ? "active" : undefined}
                  onClick={() => setPage(n)}
                >
                  {n}
                </button>
              ))}
              <button
                type="button"
                disabled={safePage >= pageCount}
                onClick={() => setPage((p) => Math.min(pageCount, p + 1))}
                aria-label="›"
              >
                ›
              </button>
            </div>
          </div>
        </div>
      ) : (
        <>
          {selected.size > 0 ? (
            <div className="batch-bar" style={{ marginBottom: 12, borderRadius: 8 }}>
              <span>
                {m.table.selected} {selected.size}
              </span>
              {onBatchDelete ? (
                <button type="button" className="btn danger" onClick={() => void runBatchDelete()}>
                  {m.table.deleteSelected}
                </button>
              ) : null}
            </div>
          ) : null}
          {pageRows.length === 0 ? (
            <p className="panel" style={{ padding: 24, textAlign: "center" }}>
              {empty}
            </p>
          ) : (
            <div className="card-grid">
              {pageRows.map((row) => {
                const id = getRowId(row);
                return (
                  <div key={id} className={`card${selected.has(id) ? " selected" : ""}`}>
                    <label className="card-check">
                      <input
                        type="checkbox"
                        checked={selected.has(id)}
                        onChange={() => toggleOne(id)}
                      />
                    </label>
                    {renderCard(row)}
                  </div>
                );
              })}
            </div>
          )}
          <div className="pagination" style={{ marginTop: 12 }}>
            <span>{totalLabel}</span>
            <div className="pages">
              <button
                type="button"
                disabled={safePage <= 1}
                onClick={() => setPage((p) => Math.max(1, p - 1))}
              >
                ‹
              </button>
              <button type="button" className="active">
                {safePage}
              </button>
              <button
                type="button"
                disabled={safePage >= pageCount}
                onClick={() => setPage((p) => Math.min(pageCount, p + 1))}
              >
                ›
              </button>
            </div>
          </div>
        </>
      )}
    </div>
  );
}
