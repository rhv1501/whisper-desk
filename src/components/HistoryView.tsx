import { useEffect, useState } from "react";
import { Check, Copy, Search, Trash2 } from "lucide-react";
import {
  clearHistory,
  copyText,
  deleteHistoryEntry,
  listHistory,
} from "../lib/tauri";
import type { TranscriptionRecord } from "../types/app";

interface HistoryViewProps {
  onError: (msg: string | null) => void;
}

export function HistoryView({ onError }: HistoryViewProps) {
  const [items, setItems] = useState<TranscriptionRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [query, setQuery] = useState("");
  const [copiedId, setCopiedId] = useState<string | null>(null);

  async function refresh() {
    setLoading(true);
    try {
      setItems(await listHistory(200));
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    refresh();
  }, []);

  async function handleCopy(item: TranscriptionRecord) {
    try {
      await copyText(item.formattedText);
      setCopiedId(item.id);
      setTimeout(() => setCopiedId(null), 1500);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleDelete(id: string) {
    try {
      await deleteHistoryEntry(id);
      setItems((prev) => prev.filter((item) => item.id !== id));
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleClearAll() {
    try {
      await clearHistory();
      setItems([]);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  const filtered = items.filter((item) =>
    item.formattedText.toLowerCase().includes(query.toLowerCase())
  );

  return (
    <div className="max-w-3xl space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">History</h1>
          <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
            Stored locally in SQLite. Manage or clear anytime.
          </p>
        </div>

        {items.length > 0 && (
          <button
            type="button"
            onClick={handleClearAll}
            className="inline-flex items-center gap-1.5 rounded-lg border border-red-200 px-3 py-1.5 text-xs font-medium text-red-600 hover:bg-red-50 dark:border-red-900/60 dark:text-red-400 dark:hover:bg-red-950/30"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Clear All
          </button>
        )}
      </div>

      <div className="relative">
        <Search className="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-neutral-400" />
        <input
          type="search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search transcriptions..."
          aria-label="Search transcriptions"
          className="w-full rounded-lg border border-neutral-200 bg-white py-2 pl-9 pr-3 text-sm dark:border-neutral-800 dark:bg-neutral-900"
        />
      </div>

      {loading ? (
        <div className="text-sm text-neutral-500">Loading history...</div>
      ) : filtered.length === 0 ? (
        <div className="rounded-xl border border-dashed border-neutral-200 p-8 text-center text-sm text-neutral-500 dark:border-neutral-800">
          {items.length === 0
            ? "No dictations recorded yet."
            : "No matching transcriptions found."}
        </div>
      ) : (
        <div className="space-y-3">
          {filtered.map((item) => (
            <div
              key={item.id}
              className="rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900"
            >
              <div className="flex items-start justify-between gap-3">
                <p className="whitespace-pre-wrap text-sm leading-relaxed text-neutral-900 dark:text-neutral-100">
                  {item.formattedText}
                </p>
                <div className="flex shrink-0 items-center gap-1.5">
                  <button
                    type="button"
                    onClick={() => handleCopy(item)}
                    aria-label="Copy transcription"
                    className="rounded-lg border border-neutral-200 p-1.5 text-neutral-500 hover:bg-neutral-100 hover:text-neutral-900 dark:border-neutral-700 dark:hover:bg-neutral-800 dark:hover:text-white"
                  >
                    {copiedId === item.id ? (
                      <Check className="h-3.5 w-3.5 text-emerald-500" />
                    ) : (
                      <Copy className="h-3.5 w-3.5" />
                    )}
                  </button>
                  <button
                    type="button"
                    onClick={() => handleDelete(item.id)}
                    aria-label="Delete transcription"
                    className="rounded-lg border border-neutral-200 p-1.5 text-neutral-500 hover:border-red-300 hover:text-red-600 dark:border-neutral-700 dark:hover:text-red-400"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>
              <div className="mt-2.5 flex flex-wrap gap-3 text-[11px] text-neutral-500">
                <span>{new Date(item.createdAt).toLocaleString()}</span>
                <span className="font-mono">{(item.durationMs / 1000).toFixed(1)}s</span>
                <span className="font-mono">{item.modelId}</span>
                <span>{item.insertionMethod}</span>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

