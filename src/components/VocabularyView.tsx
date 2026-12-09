import { useEffect, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import {
  addVocabularyEntry,
  deleteVocabularyEntry,
  listVocabulary,
  toggleVocabularyEntry,
} from "../lib/tauri";
import type { VocabularyEntry } from "../types/app";

interface VocabularyViewProps {
  onError: (msg: string | null) => void;
}

export function VocabularyView({ onError }: VocabularyViewProps) {
  const [entries, setEntries] = useState<VocabularyEntry[]>([]);
  const [spokenForm, setSpokenForm] = useState("");
  const [replacement, setReplacement] = useState("");
  const [loading, setLoading] = useState(true);

  async function refresh() {
    setLoading(true);
    try {
      setEntries(await listVocabulary());
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    refresh();
  }, []);

  async function handleAdd(e: React.FormEvent) {
    e.preventDefault();
    if (!spokenForm.trim() || !replacement.trim()) return;
    onError(null);
    try {
      const created = await addVocabularyEntry(spokenForm, replacement);
      setEntries((prev) => [created, ...prev.filter((item) => item.id !== created.id)]);
      setSpokenForm("");
      setReplacement("");
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleToggle(entry: VocabularyEntry) {
    try {
      await toggleVocabularyEntry(entry.id, !entry.enabled);
      setEntries((prev) =>
        prev.map((item) =>
          item.id === entry.id ? { ...item, enabled: !entry.enabled } : item
        )
      );
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleDelete(id: number) {
    try {
      await deleteVocabularyEntry(id);
      setEntries((prev) => prev.filter((item) => item.id !== id));
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <div className="max-w-2xl space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Vocabulary</h1>
        <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
          Define custom word or phrase replacements applied automatically after transcription.
        </p>
      </div>

      <form
        onSubmit={handleAdd}
        className="flex flex-wrap gap-2 rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900"
      >
        <input
          type="text"
          value={spokenForm}
          onChange={(e) => setSpokenForm(e.target.value)}
          placeholder="Spoken phrase (e.g. whisper desk)"
          aria-label="Spoken phrase"
          className="min-w-44 flex-1 rounded-lg border border-neutral-300 bg-transparent px-3 py-1.5 text-sm dark:border-neutral-700"
        />
        <input
          type="text"
          value={replacement}
          onChange={(e) => setReplacement(e.target.value)}
          placeholder="Replacement (e.g. WhisperDesk)"
          aria-label="Replacement text"
          className="min-w-44 flex-1 rounded-lg border border-neutral-300 bg-transparent px-3 py-1.5 text-sm dark:border-neutral-700"
        />
        <button
          type="submit"
          className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3.5 py-1.5 text-sm font-medium text-white hover:bg-emerald-700"
        >
          <Plus className="h-4 w-4" />
          Add
        </button>
      </form>

      {loading ? (
        <div className="text-sm text-neutral-500">Loading vocabulary...</div>
      ) : entries.length === 0 ? (
        <div className="rounded-xl border border-dashed border-neutral-200 p-8 text-center text-sm text-neutral-500 dark:border-neutral-800">
          No custom vocabulary rules yet.
        </div>
      ) : (
        <div className="space-y-2">
          {entries.map((entry) => (
            <div
              key={entry.id}
              className="flex items-center justify-between rounded-xl border border-neutral-200 bg-white px-4 py-3 text-sm dark:border-neutral-800 dark:bg-neutral-900"
            >
              <div className="flex items-center gap-3">
                <input
                  type="checkbox"
                  checked={entry.enabled}
                  onChange={() => handleToggle(entry)}
                  aria-label={`Enable ${entry.spokenForm}`}
                  className="h-4 w-4 accent-emerald-600"
                />
                <span className="font-mono text-neutral-500">{entry.spokenForm}</span>
                <span className="text-neutral-400">&rarr;</span>
                <span className="font-medium">{entry.replacement}</span>
              </div>
              <button
                type="button"
                onClick={() => handleDelete(entry.id)}
                aria-label={`Delete ${entry.spokenForm}`}
                className="rounded-lg p-1.5 text-neutral-400 hover:text-red-600 dark:hover:text-red-400"
              >
                <Trash2 className="h-4 w-4" />
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

