import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppStatusSnapshot,
  AudioDeviceInfo,
  ModelDownloadProgress,
  ModelInfo,
  RecordedAudioSummary,
  TranscriptionRecord,
  TranscriptionSummary,
  UserSettings,
  VocabularyEntry,
} from "../types/app";

export async function getAppStatus(): Promise<AppStatusSnapshot> {
  return invoke<AppStatusSnapshot>("get_app_status");
}

export async function checkGnomeBridge(): Promise<boolean> {
  return invoke<boolean>("check_gnome_bridge");
}

export async function getSettings(): Promise<UserSettings> {
  return invoke<UserSettings>("get_settings");
}

export async function updateSettings(settings: UserSettings): Promise<UserSettings> {
  return invoke<UserSettings>("update_settings", { settings });
}

export async function listMicrophones(): Promise<AudioDeviceInfo[]> {
  return invoke<AudioDeviceInfo[]>("list_microphones");
}

export async function startRecording(): Promise<AppStatusSnapshot> {
  return invoke<AppStatusSnapshot>("start_recording");
}

export async function stopRecording(): Promise<RecordedAudioSummary> {
  return invoke<RecordedAudioSummary>("stop_recording");
}

export async function stopAndTranscribe(): Promise<TranscriptionSummary> {
  return invoke<TranscriptionSummary>("stop_and_transcribe");
}

export async function listModels(): Promise<ModelInfo[]> {
  return invoke<ModelInfo[]>("list_models");
}

export async function downloadModel(modelId: string): Promise<ModelInfo> {
  return invoke<ModelInfo>("download_model", { modelId });
}

export async function deleteModel(modelId: string): Promise<void> {
  return invoke<void>("delete_model", { modelId });
}

export async function onModelDownloadProgress(
  handler: (progress: ModelDownloadProgress) => void
): Promise<UnlistenFn> {
  return listen<ModelDownloadProgress>("model-download-progress", (event) => {
    handler(event.payload);
  });
}

export async function cancelRecording(): Promise<AppStatusSnapshot> {
  return invoke<AppStatusSnapshot>("cancel_recording");
}

export async function onAudioLevel(handler: (rms: number) => void): Promise<UnlistenFn> {
  return listen<number>("audio-level", (event) => {
    handler(event.payload);
  });
}

export async function testStateTransition(action: "start" | "stop" | "cancel" | "reset"): Promise<AppStatusSnapshot> {
  return invoke<AppStatusSnapshot>("test_state_transition", { action });
}

export async function onAppStatusChanged(
  handler: (snapshot: AppStatusSnapshot) => void
): Promise<UnlistenFn> {
  return listen<AppStatusSnapshot>("app-status-changed", (event) => {
    handler(event.payload);
  });
}

export async function listHistory(limit = 100): Promise<TranscriptionRecord[]> {
  return invoke<TranscriptionRecord[]>("list_history", { limit });
}

export async function deleteHistoryEntry(id: string): Promise<void> {
  return invoke<void>("delete_history_entry", { id });
}

export async function clearHistory(): Promise<void> {
  return invoke<void>("clear_history");
}

export async function copyText(text: string): Promise<void> {
  return invoke<void>("copy_text", { text });
}

export async function listVocabulary(): Promise<VocabularyEntry[]> {
  return invoke<VocabularyEntry[]>("list_vocabulary");
}

export async function addVocabularyEntry(
  spokenForm: string,
  replacement: string
): Promise<VocabularyEntry> {
  return invoke<VocabularyEntry>("add_vocabulary_entry", { spokenForm, replacement });
}

export async function toggleVocabularyEntry(id: number, enabled: boolean): Promise<void> {
  return invoke<void>("toggle_vocabulary_entry", { id, enabled });
}

export async function deleteVocabularyEntry(id: number): Promise<void> {
  return invoke<void>("delete_vocabulary_entry", { id });
}

