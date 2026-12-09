import { useEffect, useState } from "react";
import { Check, Download, Trash2 } from "lucide-react";
import {
  deleteModel,
  downloadModel,
  listModels,
  onModelDownloadProgress,
  updateSettings,
} from "../lib/tauri";
import type { ModelDownloadProgress, ModelInfo, UserSettings } from "../types/app";

interface ModelsViewProps {
  settings: UserSettings | null;
  onSettingsChange: (next: UserSettings) => void;
  onError: (msg: string | null) => void;
}

const LANGUAGES = [
  { code: "en", label: "English (en)" },
  { code: "auto", label: "Auto-detect" },
  { code: "es", label: "Spanish (es)" },
  { code: "fr", label: "French (fr)" },
  { code: "de", label: "German (de)" },
  { code: "hi", label: "Hindi (hi)" },
  { code: "ja", label: "Japanese (ja)" },
];

export function ModelsView({ settings, onSettingsChange, onError }: ModelsViewProps) {
  const [models, setModels] = useState<ModelInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [downloadingId, setDownloadingId] = useState<string | null>(null);
  const [progress, setProgress] = useState<ModelDownloadProgress | null>(null);

  async function refresh() {
    setLoading(true);
    try {
      setModels(await listModels());
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    refresh();
    let unlisten: (() => void) | undefined;
    onModelDownloadProgress((p) => setProgress(p)).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  async function handleSelectModel(modelId: string) {
    if (!settings) return;
    const next = { ...settings, selectedModelId: modelId };
    onSettingsChange(next);
    try {
      await updateSettings(next);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleLanguageChange(language: string) {
    if (!settings) return;
    const next = { ...settings, language };
    onSettingsChange(next);
    try {
      await updateSettings(next);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleDownload(modelId: string) {
    onError(null);
    setDownloadingId(modelId);
    setProgress({ modelId, downloadedBytes: 0, totalBytes: 0, percent: 0 });
    try {
      await downloadModel(modelId);
      await refresh();
      await handleSelectModel(modelId);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setDownloadingId(null);
      setProgress(null);
    }
  }

  async function handleDelete(modelId: string) {
    onError(null);
    try {
      await deleteModel(modelId);
      await refresh();
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <div className="max-w-3xl space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Models</h1>
          <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
            Manage local GGML Whisper models for 100% offline speech recognition.
          </p>
        </div>

        <div className="flex items-center gap-2">
          <label htmlFor="lang-select" className="text-xs font-medium text-neutral-500">
            Language
          </label>
          <select
            id="lang-select"
            value={settings?.language ?? "en"}
            onChange={(e) => handleLanguageChange(e.target.value)}
            className="rounded-lg border border-neutral-300 bg-transparent px-3 py-1.5 text-sm dark:border-neutral-700"
          >
            {LANGUAGES.map((l) => (
              <option key={l.code} value={l.code}>
                {l.label}
              </option>
            ))}
          </select>
        </div>
      </div>

      {loading ? (
        <div className="text-sm text-neutral-500">Loading model catalog...</div>
      ) : (
        <div className="space-y-3">
          {models.map((m) => {
            const isSelected = settings?.selectedModelId === m.id;
            const isDownloading = downloadingId === m.id;
            const pct = isDownloading && progress?.modelId === m.id ? progress.percent : 0;

            return (
              <div
                key={m.id}
                className={`rounded-xl border p-4 transition-colors ${
                  isSelected
                    ? "border-emerald-500/60 bg-emerald-50/40 dark:border-emerald-500/40 dark:bg-emerald-950/20"
                    : "border-neutral-200 bg-white dark:border-neutral-800 dark:bg-neutral-900"
                }`}
              >
                <div className="flex items-start justify-between gap-4">
                  <div>
                    <div className="flex items-center gap-2">
                      <span className="font-medium">{m.name}</span>
                      <span className="rounded bg-neutral-100 px-1.5 py-0.5 font-mono text-[11px] text-neutral-600 dark:bg-neutral-800 dark:text-neutral-300">
                        ~{m.sizeMb} MB
                      </span>
                      {m.multilingual && (
                        <span className="rounded bg-blue-50 px-1.5 py-0.5 text-[11px] font-medium text-blue-700 dark:bg-blue-950/50 dark:text-blue-300">
                          Multilingual
                        </span>
                      )}
                    </div>
                    <p className="mt-1 text-xs text-neutral-500 dark:text-neutral-400">
                      {m.description}
                    </p>
                  </div>

                  <div className="flex shrink-0 items-center gap-2">
                    {m.downloaded ? (
                      <>
                        <button
                          type="button"
                          onClick={() => handleSelectModel(m.id)}
                          disabled={isSelected}
                          className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium ${
                            isSelected
                              ? "bg-emerald-600 text-white"
                              : "border border-neutral-300 hover:bg-neutral-100 dark:border-neutral-700 dark:hover:bg-neutral-800"
                          }`}
                        >
                          {isSelected && <Check className="h-3.5 w-3.5" />}
                          {isSelected ? "Active" : "Use Model"}
                        </button>
                        <button
                          type="button"
                          onClick={() => handleDelete(m.id)}
                          aria-label={`Delete ${m.name}`}
                          className="rounded-lg border border-neutral-200 p-1.5 text-neutral-500 hover:border-red-300 hover:text-red-600 dark:border-neutral-700 dark:hover:text-red-400"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </>
                    ) : (
                      <button
                        type="button"
                        onClick={() => handleDownload(m.id)}
                        disabled={downloadingId !== null}
                        className="inline-flex items-center gap-1.5 rounded-lg bg-neutral-900 px-3 py-1.5 text-xs font-medium text-white hover:bg-neutral-800 disabled:opacity-50 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-neutral-200"
                      >
                        <Download className="h-3.5 w-3.5" />
                        {isDownloading ? `Downloading ${pct}%` : "Download"}
                      </button>
                    )}
                  </div>
                </div>

                {isDownloading && (
                  <div className="mt-3 h-1.5 w-full overflow-hidden rounded-full bg-neutral-200 dark:bg-neutral-800">
                    <div
                      className="h-full bg-emerald-500 transition-all duration-150"
                      style={{ width: `${pct}%` }}
                    />
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}

