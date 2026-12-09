import { useEffect, useState } from "react";
import { Check, Loader2, Mic, X } from "lucide-react";
import {
  cancelRecording,
  getAppStatus,
  onAppStatusChanged,
  onAudioLevel,
} from "../lib/tauri";
import type { AppState } from "../types/app";

export function FloatingWidget() {
  const [state, setState] = useState<AppState>("IDLE");
  const [level, setLevel] = useState(0);

  useEffect(() => {
    document.documentElement.classList.add("dark");
    let unlistenStatus: (() => void) | undefined;
    let unlistenLevel: (() => void) | undefined;

    getAppStatus().then((s) => setState(s.state)).catch(() => {});
    onAppStatusChanged((s) => {
      setState(s.state);
      if (s.state !== "RECORDING") setLevel(0);
    }).then((fn) => {
      unlistenStatus = fn;
    });
    onAudioLevel((rms) => setLevel(Math.min(1, rms * 9))).then((fn) => {
      unlistenLevel = fn;
    });

    return () => {
      if (unlistenStatus) unlistenStatus();
      if (unlistenLevel) unlistenLevel();
    };
  }, []);

  return (
    <div
      data-tauri-drag-region
      className="flex h-screen w-screen items-center justify-between gap-2.5 rounded-full border border-neutral-700/80 bg-neutral-900/95 px-3.5 text-neutral-100 shadow-lg select-none"
    >
      <div className="flex items-center gap-2 pointer-events-none">
        {state === "RECORDING" && (
          <span className="flex h-6 w-6 items-center justify-center rounded-full bg-red-500/20 text-red-400">
            <Mic className="h-3.5 w-3.5 animate-pulse" />
          </span>
        )}
        {state === "PROCESSING" && (
          <span className="flex h-6 w-6 items-center justify-center rounded-full bg-amber-500/20 text-amber-400">
            <Loader2 className="h-3.5 w-3.5 animate-spin" />
          </span>
        )}
        {(state === "INSERTING" || state === "IDLE") && (
          <span className="flex h-6 w-6 items-center justify-center rounded-full bg-emerald-500/20 text-emerald-400">
            <Check className="h-3.5 w-3.5" />
          </span>
        )}

        <div className="flex flex-col">
          <span className="text-xs font-medium leading-tight">
            {state === "RECORDING"
              ? "Listening"
              : state === "PROCESSING"
                ? "Transcribing"
                : state === "INSERTING"
                  ? "Inserting"
                  : "Done"}
          </span>
          <div className="mt-1 h-1 w-24 overflow-hidden rounded-full bg-neutral-800">
            <div
              className="h-full rounded-full bg-emerald-400 transition-all duration-75"
              style={{ width: `${Math.round(level * 100)}%` }}
            />
          </div>
        </div>
      </div>

      {state === "RECORDING" && (
        <button
          type="button"
          onClick={() => cancelRecording()}
          aria-label="Cancel dictation"
          className="rounded-full p-1 text-neutral-400 hover:bg-neutral-800 hover:text-white"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      )}
    </div>
  );
}

