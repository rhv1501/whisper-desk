import { ShieldCheck } from "lucide-react";

export function AboutView() {
  return (
    <div className="max-w-2xl space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">About WhisperDesk</h1>
        <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
          Version 0.1.0 &middot; Privacy-first, offline-capable voice typing for Linux.
        </p>
      </div>

      <div className="rounded-xl border border-neutral-200 bg-white p-5 space-y-3 text-sm dark:border-neutral-800 dark:bg-neutral-900">
        <div className="flex items-center gap-2 font-medium text-emerald-700 dark:text-emerald-400">
          <ShieldCheck className="h-4 w-4" />
          100% Local-First Architecture
        </div>
        <p className="text-neutral-600 dark:text-neutral-400 leading-relaxed">
          All audio capture (PipeWire / CPAL), speech recognition (whisper.cpp GGML), custom
          vocabulary, and history storage (SQLite) run locally on your machine with zero cloud
          APIs or telemetry.
        </p>
        <div className="border-t border-neutral-100 pt-3 text-xs text-neutral-500 dark:border-neutral-800 space-y-1">
          <div>Global Shortcut: GNOME Shell Extension (`Super + Alt + D`) over Session D-Bus</div>
          <div>Text Insertion: Wayland Clipboard + XDG RemoteDesktop Portal</div>
        </div>
      </div>
    </div>
  );
}

