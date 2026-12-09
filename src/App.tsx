import { useEffect, useState } from "react";
import {
  Activity,
  BookOpen,
  Box,
  History,
  Info,
  Mic,
  Settings as SettingsIcon,
  ShieldCheck,
} from "lucide-react";
import {
  checkGnomeBridge,
  getAppStatus,
  getSettings,
  onAppStatusChanged,
  testStateTransition,
  updateSettings,
} from "./lib/tauri";
import { RecordingView } from "./components/RecordingView";
import { ModelsView } from "./components/ModelsView";
import { HistoryView } from "./components/HistoryView";
import { VocabularyView } from "./components/VocabularyView";
import { AboutView } from "./components/AboutView";
import type { AppStatusSnapshot, NavSection, UserSettings } from "./types/app";

const NAV_ITEMS: { id: NavSection; label: string; icon: typeof Activity }[] = [
  { id: "overview", label: "Overview", icon: Activity },
  { id: "recording", label: "Recording", icon: Mic },
  { id: "history", label: "History", icon: History },
  { id: "vocabulary", label: "Vocabulary", icon: BookOpen },
  { id: "models", label: "Models", icon: Box },
  { id: "settings", label: "Settings", icon: SettingsIcon },
  { id: "about", label: "About", icon: Info },
];

export function App() {
  const [section, setSection] = useState<NavSection>("overview");
  const [status, setStatus] = useState<AppStatusSnapshot | null>(null);
  const [settings, setSettings] = useState<UserSettings | null>(null);
  const [gnomeConnected, setGnomeConnected] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    async function init() {
      try {
        const [initialStatus, initialSettings, bridgeOk] = await Promise.all([
          getAppStatus(),
          getSettings(),
          checkGnomeBridge(),
        ]);
        setStatus(initialStatus);
        setSettings(initialSettings);
        setGnomeConnected(bridgeOk);
        unlisten = await onAppStatusChanged((snapshot) => {
          setStatus(snapshot);
        });
      } catch (err) {
        setError(err instanceof Error ? err.message : String(err));
      }
    }

    init();
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  useEffect(() => {
    const root = document.documentElement;
    if (!settings) return;
    if (settings.theme === "dark") {
      root.classList.add("dark");
    } else if (settings.theme === "light") {
      root.classList.remove("dark");
    } else {
      const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
      root.classList.toggle("dark", prefersDark);
    }
  }, [settings?.theme]);

  async function handleThemeChange(theme: UserSettings["theme"]) {
    if (!settings) return;
    const next = { ...settings, theme };
    setSettings(next);
    try {
      const saved = await updateSettings(next);
      setSettings(saved);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleStateAction(action: "start" | "stop" | "cancel" | "reset") {
    try {
      setError(null);
      const next = await testStateTransition(action);
      setStatus(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-neutral-50 text-neutral-900 dark:bg-neutral-950 dark:text-neutral-100">
      {/* Sidebar */}
      <aside className="flex w-56 shrink-0 flex-col border-r border-neutral-200 bg-neutral-100/70 p-3 dark:border-neutral-800 dark:bg-neutral-900/60">
        <div className="mb-5 flex items-center gap-2.5 px-2 pt-1">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-emerald-600 text-white shadow-sm">
            <Mic className="h-4 w-4" />
          </div>
          <div>
            <div className="text-sm font-semibold tracking-tight">WhisperDesk</div>
            <div className="text-[11px] text-neutral-500 dark:text-neutral-400">
              Offline Voice Typing
            </div>
          </div>
        </div>

        <nav className="flex-1 space-y-1" aria-label="Primary Navigation">
          {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
            const active = section === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => setSection(id)}
                className={`flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm font-medium transition-colors ${
                  active
                    ? "bg-white text-neutral-900 shadow-xs dark:bg-neutral-800 dark:text-white"
                    : "text-neutral-600 hover:bg-neutral-200/60 hover:text-neutral-900 dark:text-neutral-400 dark:hover:bg-neutral-800/60 dark:hover:text-neutral-100"
                }`}
              >
                <Icon className="h-4 w-4" />
                {label}
              </button>
            );
          })}
        </nav>

        <div className="mt-auto rounded-lg border border-neutral-200 bg-white/80 p-2.5 text-xs dark:border-neutral-800 dark:bg-neutral-900">
          <div className="flex items-center gap-1.5 font-medium text-emerald-700 dark:text-emerald-400">
            <ShieldCheck className="h-3.5 w-3.5" />
            Local-First Privacy
          </div>
          <div className="mt-1 text-neutral-500 dark:text-neutral-400">
            State:{" "}
            <span className="font-mono font-medium text-neutral-800 dark:text-neutral-200">
              {status?.state ?? "LOADING"}
            </span>
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 overflow-y-auto p-6">
        {error && (
          <div
            role="alert"
            className="mb-4 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
          >
            {error}
          </div>
        )}

        {section === "overview" && (
          <div className="max-w-3xl space-y-6">
            <div>
              <h1 className="text-2xl font-semibold tracking-tight">Overview</h1>
              <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
                Phase 1 Foundation — System status, state machine, and local database health.
              </p>
            </div>

            <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
              <div className="rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
                <div className="text-xs font-medium uppercase tracking-wider text-neutral-500">
                  Engine State
                </div>
                <div className="mt-1 font-mono text-lg font-semibold">
                  {status?.state ?? "..."}
                </div>
              </div>
              <div className="rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
                <div className="text-xs font-medium uppercase tracking-wider text-neutral-500">
                  Session Type
                </div>
                <div className="mt-1 text-lg font-semibold">
                  {status?.platform.desktop ?? "Linux"} ({status?.platform.sessionType ?? "..."})
                </div>
              </div>
              <div className="rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
                <div className="text-xs font-medium uppercase tracking-wider text-neutral-500">
                  GNOME Shortcut
                </div>
                <div className="mt-1 text-lg font-semibold">
                  {gnomeConnected ? "Connected (Super+Alt+D)" : "Not Detected"}
                </div>
              </div>
            </div>

            <div className="rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
              <h2 className="text-sm font-semibold">State Machine Verification</h2>
              <p className="mt-1 text-xs text-neutral-500 dark:text-neutral-400">
                Active Session: <span className="font-mono">{status?.activeSessionId ?? "none"}</span>
              </p>
              <div className="mt-3 flex flex-wrap gap-2">
                <button
                  type="button"
                  onClick={() => handleStateAction("start")}
                  className="rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-emerald-700"
                >
                  Start Session
                </button>
                <button
                  type="button"
                  onClick={() => handleStateAction("stop")}
                  className="rounded-lg bg-neutral-900 px-3 py-1.5 text-xs font-medium text-white hover:bg-neutral-800 dark:bg-neutral-700 dark:hover:bg-neutral-600"
                >
                  Stop &amp; Process
                </button>
                <button
                  type="button"
                  onClick={() => handleStateAction("cancel")}
                  className="rounded-lg border border-neutral-300 px-3 py-1.5 text-xs font-medium hover:bg-neutral-100 dark:border-neutral-700 dark:hover:bg-neutral-800"
                >
                  Cancel
                </button>
                <button
                  type="button"
                  onClick={() => handleStateAction("reset")}
                  className="rounded-lg border border-neutral-300 px-3 py-1.5 text-xs font-medium hover:bg-neutral-100 dark:border-neutral-700 dark:hover:bg-neutral-800"
                >
                  Reset to Idle
                </button>
              </div>
            </div>
          </div>
        )}

        {section === "settings" && settings && (
          <div className="max-w-2xl space-y-6">
            <div>
              <h1 className="text-2xl font-semibold tracking-tight">Settings</h1>
              <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
                Persisted locally in SQLite.
              </p>
            </div>
            <div className="space-y-4 rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
              <div className="flex items-center justify-between">
                <div>
                  <div className="text-sm font-medium">Appearance</div>
                  <div className="text-xs text-neutral-500">Choose light, dark, or system theme</div>
                </div>
                <select
                  aria-label="Theme"
                  value={settings.theme}
                  onChange={(e) => handleThemeChange(e.target.value as UserSettings["theme"])}
                  className="rounded-lg border border-neutral-300 bg-transparent px-3 py-1.5 text-sm dark:border-neutral-700"
                >
                  <option value="system">System</option>
                  <option value="light">Light</option>
                  <option value="dark">Dark</option>
                </select>
              </div>

              <div className="flex items-center justify-between border-t border-neutral-100 pt-4 dark:border-neutral-800">
                <div>
                  <div className="text-sm font-medium">Auto-Paste on Dictation</div>
                  <div className="text-xs text-neutral-500">
                    Send paste shortcut via Wayland RemoteDesktop portal after copying
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Auto-Paste on Dictation"
                  checked={settings.autoPaste}
                  onChange={async (e) => {
                    const next = { ...settings, autoPaste: e.target.checked };
                    setSettings(next);
                    await updateSettings(next);
                  }}
                  className="h-4 w-4 accent-emerald-600"
                />
              </div>

              <div className="flex items-center justify-between border-t border-neutral-100 pt-4 dark:border-neutral-800">
                <div>
                  <div className="text-sm font-medium">Use Ctrl+Shift+V (Terminal Mode)</div>
                  <div className="text-xs text-neutral-500">
                    Enable when dictating primarily into Linux terminal emulators
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Use Ctrl+Shift+V"
                  checked={settings.pasteWithShift}
                  onChange={async (e) => {
                    const next = { ...settings, pasteWithShift: e.target.checked };
                    setSettings(next);
                    await updateSettings(next);
                  }}
                  className="h-4 w-4 accent-emerald-600"
                />
              </div>

              <div className="flex items-center justify-between border-t border-neutral-100 pt-4 dark:border-neutral-800">
                <div>
                  <div className="text-sm font-medium">Voice Commands</div>
                  <div className="text-xs text-neutral-500">
                    Convert spoken phrases like &ldquo;new line&rdquo; and &ldquo;new paragraph&rdquo;
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Voice Commands"
                  checked={settings.enableVoiceCommands}
                  onChange={async (e) => {
                    const next = { ...settings, enableVoiceCommands: e.target.checked };
                    setSettings(next);
                    await updateSettings(next);
                  }}
                  className="h-4 w-4 accent-emerald-600"
                />
              </div>

              <div className="flex items-center justify-between border-t border-neutral-100 pt-4 dark:border-neutral-800">
                <div>
                  <div className="text-sm font-medium">Remove Speech Fillers</div>
                  <div className="text-xs text-neutral-500">
                    Strip hesitations like &ldquo;um&rdquo;, &ldquo;uh&rdquo;, &ldquo;aah&rdquo;, and &ldquo;aaa&rdquo;
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Remove Speech Fillers"
                  checked={settings.removeFillers}
                  onChange={async (e) => {
                    const next = { ...settings, removeFillers: e.target.checked };
                    setSettings(next);
                    await updateSettings(next);
                  }}
                  className="h-4 w-4 accent-emerald-600"
                />
              </div>

              <div className="flex items-center justify-between border-t border-neutral-100 pt-4 dark:border-neutral-800">
                <div>
                  <div className="text-sm font-medium">Smart Self-Correction</div>
                  <div className="text-xs text-neutral-500">
                    Resolve mid-sentence corrections (e.g. &ldquo;at 5 pm oh sorry no it is at 6pm&rdquo; &rarr; &ldquo;at 6pm&rdquo;)
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Smart Self-Correction"
                  checked={settings.smartSelfCorrection}
                  onChange={async (e) => {
                    const next = { ...settings, smartSelfCorrection: e.target.checked };
                    setSettings(next);
                    await updateSettings(next);
                  }}
                  className="h-4 w-4 accent-emerald-600"
                />
              </div>

              <div className="flex items-center justify-between border-t border-neutral-100 pt-4 dark:border-neutral-800">
                <div>
                  <div className="text-sm font-medium">Save Transcription History</div>
                  <div className="text-xs text-neutral-500">
                    Store past dictations locally in SQLite (disable for ephemeral mode)
                  </div>
                </div>
                <input
                  type="checkbox"
                  aria-label="Save Transcription History"
                  checked={settings.saveHistory}
                  onChange={async (e) => {
                    const next = { ...settings, saveHistory: e.target.checked };
                    setSettings(next);
                    await updateSettings(next);
                  }}
                  className="h-4 w-4 accent-emerald-600"
                />
              </div>
            </div>
          </div>
        )}

        {section === "recording" && (
          <RecordingView
            appState={status?.state ?? "INITIALIZING"}
            settings={settings}
            onSettingsChange={setSettings}
            onError={setError}
          />
        )}

        {section === "models" && (
          <ModelsView
            settings={settings}
            onSettingsChange={setSettings}
            onError={setError}
          />
        )}

        {section === "history" && <HistoryView onError={setError} />}

        {section === "vocabulary" && <VocabularyView onError={setError} />}

        {section === "about" && <AboutView />}
      </main>
    </div>
  );
}

