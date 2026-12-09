use crate::error::WhisperDeskError;
use crate::services::audio::{ActiveCapture, AudioDeviceInfo, AudioManager, RecordedAudioSummary};
use crate::services::commands_engine::CommandEngine;
use crate::services::history::{HistoryManager, NewTranscriptionRecord, TranscriptionRecord};
use crate::services::insertion::TextInsertionService;
use crate::services::models::{ModelInfo, ModelManager};
use crate::services::notifications::NotificationManager;
use crate::services::settings::{SettingsManager, UserSettings};
use crate::services::shortcuts::ShortcutManager;
use crate::services::text_processor::{TextProcessingOptions, TextProcessor};
use crate::services::transcription::{TranscriptionManager, TranscriptionSummary};
use crate::services::vocabulary::{VocabularyEntry, VocabularyManager};
use crate::state::{AppState, AppStatusSnapshot, StateMachine};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct AppContext {
    pub state_machine: Arc<Mutex<StateMachine>>,
    pub settings_manager: Arc<SettingsManager>,
    pub transcription_manager: Arc<TranscriptionManager>,
    pub history_manager: Arc<HistoryManager>,
    pub vocabulary_manager: Arc<VocabularyManager>,
    pub active_capture: Arc<std::sync::Mutex<Option<ActiveCapture>>>,
}

fn set_widget_visible(app: &AppHandle, visible: bool) {
    if let Some(widget) = app.get_webview_window("widget") {
        if visible {
            let _ = widget.show();
        } else {
            let _ = widget.hide();
        }
    }
}

pub async fn start_dictation_flow(
    app: &AppHandle,
    ctx: &AppContext,
) -> Result<AppStatusSnapshot, WhisperDeskError> {
    let settings = ctx.settings_manager.load().await?;

    let session_id = {
        let mut sm = ctx.state_machine.lock().await;
        sm.start_recording()?
    };

    set_widget_visible(app, true);

    let app_level = app.clone();
    let on_level = Arc::new(move |rms: f32| {
        let _ = app_level.emit("audio-level", rms);
    });

    let app_err = app.clone();
    let sm_err = Arc::clone(&ctx.state_machine);
    let on_error = Arc::new(move |msg: String| {
        tracing::error!("Audio capture error: {msg}");
        let app_c = app_err.clone();
        let sm_c = Arc::clone(&sm_err);
        tauri::async_runtime::spawn(async move {
            let mut sm = sm_c.lock().await;
            sm.reset_to_idle();
            let _ = app_c.emit("app-status-changed", sm.snapshot());
            let _ = app_c.emit("audio-error", &msg);
            set_widget_visible(&app_c, false);
            NotificationManager::info("WhisperDesk Audio Error", &msg);
        });
    });

    match AudioManager::start_capture(session_id, settings.selected_microphone, on_level, on_error)
    {
        Ok(capture) => {
            let mut guard = ctx
                .active_capture
                .lock()
                .map_err(|_| WhisperDeskError::Audio("Capture lock poisoned".into()))?;
            *guard = Some(capture);
        }
        Err(err) => {
            let mut sm = ctx.state_machine.lock().await;
            sm.reset_to_idle();
            let _ = app.emit("app-status-changed", sm.snapshot());
            set_widget_visible(app, false);
            return Err(err);
        }
    }

    let snapshot = {
        let sm = ctx.state_machine.lock().await;
        sm.snapshot()
    };
    let _ = app.emit("app-status-changed", &snapshot);
    Ok(snapshot)
}

pub async fn stop_and_insert_flow(
    app: &AppHandle,
    ctx: &AppContext,
    insert_into_desktop: bool,
) -> Result<TranscriptionSummary, WhisperDeskError> {
    {
        let mut sm = ctx.state_machine.lock().await;
        sm.stop_recording()?;
        let _ = app.emit("app-status-changed", sm.snapshot());
    }

    let capture = {
        let mut guard = ctx
            .active_capture
            .lock()
            .map_err(|_| WhisperDeskError::Audio("Capture lock poisoned".into()))?;
        guard
            .take()
            .ok_or_else(|| WhisperDeskError::Audio("No active audio capture".into()))?
    };

    let recorded = match tokio::task::spawn_blocking(move || capture.stop()).await {
        Ok(Ok(rec)) => rec,
        Ok(Err(e)) => {
            let mut sm = ctx.state_machine.lock().await;
            sm.reset_to_idle();
            let _ = app.emit("app-status-changed", sm.snapshot());
            set_widget_visible(app, false);
            return Err(e);
        }
        Err(e) => {
            let mut sm = ctx.state_machine.lock().await;
            sm.reset_to_idle();
            let _ = app.emit("app-status-changed", sm.snapshot());
            set_widget_visible(app, false);
            return Err(WhisperDeskError::Audio(format!(
                "Stop capture task failed: {e}"
            )));
        }
    };

    let settings = ctx.settings_manager.load().await?;
    let mut summary = match ctx
        .transcription_manager
        .transcribe_recording(&recorded, &settings.selected_model_id, &settings.language)
        .await
    {
        Ok(res) => res,
        Err(err) => {
            let mut sm = ctx.state_machine.lock().await;
            sm.reset_to_idle();
            let _ = app.emit("app-status-changed", sm.snapshot());
            set_widget_visible(app, false);
            NotificationManager::info("WhisperDesk Error", &err.to_string());
            return Err(err);
        }
    };

    let raw_text = summary.text.clone();
    if !raw_text.trim().is_empty() {
        let vocab_entries = ctx.vocabulary_manager.list().await.unwrap_or_default();
        let after_commands = CommandEngine::apply(&raw_text, settings.enable_voice_commands);
        let after_vocab = VocabularyManager::apply_rules(&after_commands, &vocab_entries);
        summary.text = TextProcessor::process(
            &after_vocab,
            TextProcessingOptions {
                remove_fillers: settings.remove_fillers,
                smart_self_correction: settings.smart_self_correction,
            },
        );
    }

    let mut inserted = false;
    let mut insertion_method = "none";

    if insert_into_desktop && !summary.text.trim().is_empty() {
        {
            let mut sm = ctx.state_machine.lock().await;
            sm.finish_processing_and_insert()?;
            let _ = app.emit("app-status-changed", sm.snapshot());
        }

        // Hide the floating widget before sending Ctrl+V so Wayland focus stays on the target app.
        set_widget_visible(app, false);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        match TextInsertionService::insert_text(
            app,
            &summary.text,
            settings.auto_paste,
            settings.paste_with_shift,
        )
        .await
        {
            Ok(outcome) => {
                inserted = true;
                insertion_method = outcome.as_str();
            }
            Err(err) => {
                tracing::warn!("Text insertion error: {err}");
            }
        }

        let mut sm = ctx.state_machine.lock().await;
        let _ = sm.complete_session();
        let _ = app.emit("app-status-changed", sm.snapshot());
    } else {
        let mut sm = ctx.state_machine.lock().await;
        sm.reset_to_idle();
        let _ = app.emit("app-status-changed", sm.snapshot());
        set_widget_visible(app, false);
    }

    if settings.save_history && !summary.text.trim().is_empty() {
        if let Err(err) = ctx
            .history_manager
            .record(NewTranscriptionRecord {
                id: &summary.session_id,
                duration_ms: summary.duration_ms as i64,
                language: &summary.language,
                model_id: &summary.model_id,
                raw_text: &raw_text,
                formatted_text: &summary.text,
                inserted,
                insertion_method,
            })
            .await
        {
            tracing::warn!("Failed to record transcription history: {err}");
        }
    }

    let _ = app.emit("dictation-completed", &summary);

    Ok(summary)
}

pub async fn cancel_dictation_flow(
    app: &AppHandle,
    ctx: &AppContext,
) -> Result<AppStatusSnapshot, WhisperDeskError> {
    let capture = {
        let mut guard = ctx
            .active_capture
            .lock()
            .map_err(|_| WhisperDeskError::Audio("Capture lock poisoned".into()))?;
        guard.take()
    };

    if let Some(cap) = capture {
        let _ = tokio::task::spawn_blocking(move || cap.stop()).await;
    }

    let snapshot = {
        let mut sm = ctx.state_machine.lock().await;
        sm.reset_to_idle();
        sm.snapshot()
    };
    let _ = app.emit("app-status-changed", &snapshot);
    set_widget_visible(app, false);
    Ok(snapshot)
}

pub async fn handle_global_shortcut_trigger(app: AppHandle, ctx: AppContext, _action: String) {
    let current_state = {
        let sm = ctx.state_machine.lock().await;
        sm.snapshot().state
    };

    match current_state {
        AppState::Idle => {
            if let Err(e) = start_dictation_flow(&app, &ctx).await {
                tracing::error!("Global shortcut start failed: {e}");
                NotificationManager::info("WhisperDesk Error", &e.to_string());
            }
        }
        AppState::Recording | AppState::Paused => {
            if let Err(e) = stop_and_insert_flow(&app, &ctx, true).await {
                tracing::error!("Global shortcut transcribe/insert failed: {e}");
            }
        }
        other => {
            tracing::debug!("Ignoring global shortcut while in state {other}");
        }
    }
}

#[tauri::command]
pub async fn get_app_status(
    ctx: State<'_, AppContext>,
) -> Result<AppStatusSnapshot, WhisperDeskError> {
    let sm = ctx.state_machine.lock().await;
    Ok(sm.snapshot())
}

#[tauri::command]
pub async fn check_gnome_bridge() -> bool {
    ShortcutManager::check_gnome_bridge().await
}

#[tauri::command]
pub async fn get_settings(ctx: State<'_, AppContext>) -> Result<UserSettings, WhisperDeskError> {
    ctx.settings_manager.load().await
}

#[tauri::command]
pub async fn update_settings(
    ctx: State<'_, AppContext>,
    settings: UserSettings,
) -> Result<UserSettings, WhisperDeskError> {
    ctx.settings_manager.save(&settings).await?;
    Ok(settings)
}

#[tauri::command]
pub async fn list_microphones() -> Result<Vec<AudioDeviceInfo>, WhisperDeskError> {
    tokio::task::spawn_blocking(AudioManager::list_input_devices)
        .await
        .map_err(|e| WhisperDeskError::Audio(format!("Device enumeration task failed: {e}")))?
}

#[tauri::command]
pub async fn list_models() -> Result<Vec<ModelInfo>, WhisperDeskError> {
    tokio::task::spawn_blocking(ModelManager::list_models)
        .await
        .map_err(|e| WhisperDeskError::Model(format!("Model listing task failed: {e}")))?
}

#[tauri::command]
pub async fn download_model(app: AppHandle, model_id: String) -> Result<ModelInfo, WhisperDeskError> {
    let app_prog = app.clone();
    ModelManager::download_model(&model_id, move |progress| {
        let _ = app_prog.emit("model-download-progress", progress);
    })
    .await?;

    let models = ModelManager::list_models()?;
    models
        .into_iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| WhisperDeskError::Model(format!("Model '{model_id}' not found after download")))
}

#[tauri::command]
pub async fn delete_model(
    ctx: State<'_, AppContext>,
    model_id: String,
) -> Result<(), WhisperDeskError> {
    let settings = ctx.settings_manager.load().await?;
    if settings.selected_model_id == model_id {
        ctx.transcription_manager.unload_model().await;
    }
    ModelManager::delete_model(&model_id)
}

#[tauri::command]
pub async fn start_recording(
    app: AppHandle,
    ctx: State<'_, AppContext>,
) -> Result<AppStatusSnapshot, WhisperDeskError> {
    start_dictation_flow(&app, &ctx).await
}

#[tauri::command]
pub async fn stop_recording(
    app: AppHandle,
    ctx: State<'_, AppContext>,
) -> Result<RecordedAudioSummary, WhisperDeskError> {
    {
        let mut sm = ctx.state_machine.lock().await;
        sm.stop_recording()?;
        let _ = app.emit("app-status-changed", sm.snapshot());
    }

    let capture = {
        let mut guard = ctx
            .active_capture
            .lock()
            .map_err(|_| WhisperDeskError::Audio("Capture lock poisoned".into()))?;
        guard
            .take()
            .ok_or_else(|| WhisperDeskError::Audio("No active audio capture".into()))?
    };

    let recorded = tokio::task::spawn_blocking(move || capture.stop())
        .await
        .map_err(|e| WhisperDeskError::Audio(format!("Stop capture task failed: {e}")))??;

    {
        let mut sm = ctx.state_machine.lock().await;
        sm.reset_to_idle();
        let _ = app.emit("app-status-changed", sm.snapshot());
    }
    set_widget_visible(&app, false);

    Ok(recorded.summary())
}

#[tauri::command]
pub async fn stop_and_transcribe(
    app: AppHandle,
    ctx: State<'_, AppContext>,
) -> Result<TranscriptionSummary, WhisperDeskError> {
    stop_and_insert_flow(&app, &ctx, false).await
}

#[tauri::command]
pub async fn cancel_recording(
    app: AppHandle,
    ctx: State<'_, AppContext>,
) -> Result<AppStatusSnapshot, WhisperDeskError> {
    cancel_dictation_flow(&app, &ctx).await
}

#[tauri::command]
pub async fn list_history(
    ctx: State<'_, AppContext>,
    limit: Option<i64>,
) -> Result<Vec<TranscriptionRecord>, WhisperDeskError> {
    ctx.history_manager.list(limit.unwrap_or(100)).await
}

#[tauri::command]
pub async fn delete_history_entry(
    ctx: State<'_, AppContext>,
    id: String,
) -> Result<(), WhisperDeskError> {
    ctx.history_manager.delete_entry(&id).await
}

#[tauri::command]
pub async fn clear_history(ctx: State<'_, AppContext>) -> Result<(), WhisperDeskError> {
    ctx.history_manager.clear_all().await
}

#[tauri::command]
pub async fn copy_text(app: AppHandle, text: String) -> Result<(), WhisperDeskError> {
    TextInsertionService::write_clipboard(&app, &text)
}

#[tauri::command]
pub async fn list_vocabulary(
    ctx: State<'_, AppContext>,
) -> Result<Vec<VocabularyEntry>, WhisperDeskError> {
    ctx.vocabulary_manager.list().await
}

#[tauri::command]
pub async fn add_vocabulary_entry(
    ctx: State<'_, AppContext>,
    spoken_form: String,
    replacement: String,
) -> Result<VocabularyEntry, WhisperDeskError> {
    ctx.vocabulary_manager.add(&spoken_form, &replacement).await
}

#[tauri::command]
pub async fn toggle_vocabulary_entry(
    ctx: State<'_, AppContext>,
    id: i64,
    enabled: bool,
) -> Result<(), WhisperDeskError> {
    ctx.vocabulary_manager.set_enabled(id, enabled).await
}

#[tauri::command]
pub async fn delete_vocabulary_entry(
    ctx: State<'_, AppContext>,
    id: i64,
) -> Result<(), WhisperDeskError> {
    ctx.vocabulary_manager.delete(id).await
}

#[tauri::command]
pub async fn test_state_transition(
    app: AppHandle,
    ctx: State<'_, AppContext>,
    action: String,
) -> Result<AppStatusSnapshot, WhisperDeskError> {
    let mut sm = ctx.state_machine.lock().await;
    match action.as_str() {
        "start" => {
            sm.start_recording()?;
        }
        "stop" => {
            sm.stop_recording()?;
            sm.finish_processing_and_insert()?;
            sm.complete_session()?;
        }
        "cancel" => {
            sm.cancel()?;
        }
        "reset" => {
            sm.reset_to_idle();
        }
        other => {
            return Err(WhisperDeskError::InvalidStateTransition {
                from: sm.snapshot().state.to_string(),
                action: other.to_string(),
            });
        }
    }
    let snapshot = sm.snapshot();
    let _ = app.emit("app-status-changed", &snapshot);
    Ok(snapshot)
}
