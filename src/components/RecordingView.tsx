import { useEffect, useState } from "react";
import { Mic, RefreshCw, Square, X } from "lucide-react";
import {
  cancelRecording,
  listMicrophones,
  onAudioLevel,
  startRecording,
  stopAndTranscribe,
  updateSettings,
} from "../lib/tauri";
import type {
  AppState,
  AudioDeviceInfo,
  TranscriptionSummary,
  UserSettings,
} from "../types/app";

interface RecordingViewProps {
  appState: AppState;
  settings: UserSettings | null;
  onSettingsChange: (next: UserSettings) => void;
  onError: (msg: string | null) => void;
}

export function RecordingView({
  appState,
  settings,
  onSettingsChange,
  onError,
}: RecordingViewProps) {
  const [devices, setDevices] = useState<AudioDeviceInfo[]>([]);
  const [loadingDevices, setLoadingDevices] = useState(false);
  const [audioLevel, setAudioLevel] = useState(0);
  const [lastResult, setLastResult] = useState<TranscriptionSummary | null>(null);

  const isRecording = appState === "RECORDING";
  const isProcessing = appState === "PROCESSING";
  const isBusy = appState !== "IDLE" && !isRecording;

  async function refreshDevices() {
    setLoadingDevices(true);
    try {
      const list = await listMicrophones();
      setDevices(list);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoadingDevices(false);
    }
  }

  useEffect(() => {
    refreshDevices();
    let unlisten: (() => void) | undefined;
    onAudioLevel((rms) => {
      setAudioLevel(Math.min(1, rms * 8));
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  async function handleSelectMic(value: string) {
    if (!settings) return;
    const next: UserSettings = {
      ...settings,
      selectedMicrophone: value === "" ? null : value,
    };
    onSettingsChange(next);
    try {
      await updateSettings(next);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleStart() {
    onError(null);
    setAudioLevel(0);
    try {
      await startRecording();
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleStopAndTranscribe() {
    onError(null);
    try {
      const summary = await stopAndTranscribe();
      setLastResult(summary);
      setAudioLevel(0);
    } catch (err) {
      setAudioLevel(0);
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleCancel() {
    onError(null);
    try {
      await cancelRecording();
      setAudioLevel(0);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <div className="max-w-2xl space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Recording</h1>
        <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
          Capture 16 kHz mono audio via PipeWire and transcribe locally with{" "}
          <span className="font-mono">{settings?.selectedModelId ?? "ggml-base.en-q5_1"}</span>.
        </p>
      </div>

      {/* Microphone Selector */}
      <div className="rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
        <div className="flex items-center justify-between">
          <label htmlFor="mic-select" className="text-sm font-medium">
            Input Microphone
          </label>
          <button
            type="button"
            onClick={refreshDevices}
            disabled={loadingDevices || isRecording || isProcessing}
            className="inline-flex items-center gap-1.5 rounded-lg border border-neutral-200 px-2.5 py-1 text-xs font-medium hover:bg-neutral-100 disabled:opacity-50 dark:border-neutral-700 dark:hover:bg-neutral-800"
          >
            <RefreshCw className={`h-3 w-3 ${loadingDevices ? "animate-spin" : ""}`} />
            Refresh
          </button>
        </div>

        <select
          id="mic-select"
          disabled={isRecording || isProcessing}
          value={settings?.selectedMicrophone ?? ""}
          onChange={(e) => handleSelectMic(e.target.value)}
          className="mt-2.5 w-full rounded-lg border border-neutral-300 bg-transparent px-3 py-2 text-sm disabled:opacity-50 dark:border-neutral-700"
        >
          <option value="">System Default</option>
          {devices.map((dev) => (
            <option key={dev.id} value={dev.id}>
              {dev.name} {dev.isDefault ? "(Default)" : ""}
            </option>
          ))}
        </select>
      </div>

      {/* Capture Controls & Level Meter */}
      <div className="rounded-xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-neutral-900">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <span
              className={`h-2.5 w-2.5 rounded-full ${
                isRecording
                  ? "animate-pulse bg-red-500"
                  : isProcessing
                    ? "animate-pulse bg-amber-500"
                    : "bg-neutral-300 dark:bg-neutral-700"
              }`}
            />
            <span className="text-sm font-medium">
              {isRecording
                ? "Listening..."
                : isProcessing
                  ? "Transcribing locally..."
                  : "Ready to dictate"}
            </span>
          </div>
          <span className="font-mono text-xs text-neutral-500">{appState}</span>
        </div>

        <div
          aria-label="Audio input level"
          className="mt-4 h-3 w-full overflow-hidden rounded-full bg-neutral-100 dark:bg-neutral-800"
        >
          <div
            className="h-full rounded-full bg-emerald-500 transition-all duration-75"
            style={{ width: `${Math.round(audioLevel * 100)}%` }}
          />
        </div>

        <div className="mt-5 flex flex-wrap gap-2.5">
          {!isRecording ? (
            <button
              type="button"
              onClick={handleStart}
              disabled={isBusy}
              className="inline-flex items-center gap-2 rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium text-white hover:bg-emerald-700 disabled:opacity-50"
            >
              <Mic className="h-4 w-4" />
              {isProcessing ? "Transcribing..." : "Start Recording"}
            </button>
          ) : (
            <>
              <button
                type="button"
                onClick={handleStopAndTranscribe}
                className="inline-flex items-center gap-2 rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-700"
              >
                <Square className="h-3.5 w-3.5 fill-current" />
                Stop &amp; Transcribe
              </button>
              <button
                type="button"
                onClick={handleCancel}
                className="inline-flex items-center gap-1.5 rounded-lg border border-neutral-300 px-3 py-2 text-sm font-medium hover:bg-neutral-100 dark:border-neutral-700 dark:hover:bg-neutral-800"
              >
                <X className="h-4 w-4" />
                Cancel
              </button>
            </>
          )}
        </div>
      </div>

      {/* Transcription Result */}
      {lastResult && (
        <div className="rounded-xl border border-emerald-200 bg-emerald-50/60 p-4 dark:border-emerald-900/50 dark:bg-emerald-950/30">
          <div className="flex items-center justify-between text-xs text-emerald-800 dark:text-emerald-300">
            <span className="font-medium">Offline Transcription Result</span>
            <span className="font-mono">
              Audio {(lastResult.durationMs / 1000).toFixed(2)}s · Inference{" "}
              {lastResult.inferenceMs}ms
            </span>
          </div>
          <p className="mt-2.5 rounded-lg bg-white/90 p-3 text-sm leading-relaxed text-neutral-900 dark:bg-neutral-900/90 dark:text-neutral-100">
            {lastResult.text || "(No speech detected after VAD silence trim)"}
          </p>
        </div>
      )}
    </div>
  );
}
