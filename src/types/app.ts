export type AppState =
  | "INITIALIZING"
  | "IDLE"
  | "RECORDING"
  | "PAUSED"
  | "PROCESSING"
  | "INSERTING"
  | "CANCELLED"
  | "ERROR";

export type NavSection =
  | "overview"
  | "recording"
  | "history"
  | "vocabulary"
  | "models"
  | "settings"
  | "about";

export interface AppStatusSnapshot {
  state: AppState;
  activeSessionId: string | null;
  lastError: string | null;
  dbReady: boolean;
  platform: {
    os: string;
    desktop: string;
    sessionType: string;
  };
}

export interface AudioDeviceInfo {
  id: string;
  name: string;
  isDefault: boolean;
}

export interface RecordedAudioSummary {
  sessionId: string;
  wavPath: string;
  sampleCount: number;
  durationMs: number;
  rms: number;
}

export interface ModelInfo {
  id: string;
  name: string;
  filename: string;
  url: string;
  sizeMb: number;
  multilingual: boolean;
  description: string;
  downloaded: boolean;
  filePath: string | null;
}

export interface ModelDownloadProgress {
  modelId: string;
  downloadedBytes: number;
  totalBytes: number;
  percent: number;
}

export interface TranscriptionSummary {
  sessionId: string;
  wavPath: string;
  durationMs: number;
  inferenceMs: number;
  modelId: string;
  language: string;
  text: string;
}

export interface UserSettings {
  theme: "system" | "light" | "dark";
  language: string;
  selectedModelId: string;
  selectedMicrophone: string | null;
  saveHistory: boolean;
  autoPaste: boolean;
  pasteWithShift: boolean;
  enableVoiceCommands: boolean;
  removeFillers: boolean;
  smartSelfCorrection: boolean;
  shortcutMode: "toggle" | "push_to_talk";
}

export interface TranscriptionRecord {
  id: string;
  createdAt: number;
  durationMs: number;
  language: string | null;
  modelId: string;
  rawText: string;
  formattedText: string;
  inserted: boolean;
  insertionMethod: string;
}

export interface VocabularyEntry {
  id: number;
  spokenForm: string;
  replacement: string;
  enabled: boolean;
  createdAt: number;
}

