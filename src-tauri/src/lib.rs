pub mod commands;
pub mod db;
pub mod error;
pub mod services;
pub mod state;

use commands::{handle_global_shortcut_trigger, AppContext};
use services::history::HistoryManager;
use services::settings::SettingsManager;
use services::shortcuts::ShortcutManager;
use services::transcription::TranscriptionManager;
use services::vocabulary::VocabularyManager;
use state::StateMachine;
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

fn init_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("whisperdesk=info,warn"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_logging();
    tracing::info!("Starting WhisperDesk");

    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let pool = tauri::async_runtime::block_on(db::init_db())
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

            let state_machine = Arc::new(Mutex::new(StateMachine::new()));
            {
                let mut sm = state_machine.blocking_lock();
                sm.mark_ready();
            }

            let settings_manager = Arc::new(SettingsManager::new(pool.clone()));
            let history_manager = Arc::new(HistoryManager::new(pool.clone()));
            let vocabulary_manager = Arc::new(VocabularyManager::new(pool));
            let transcription_manager = Arc::new(TranscriptionManager::new());
            let ctx = AppContext {
                state_machine,
                settings_manager,
                transcription_manager,
                history_manager,
                vocabulary_manager,
                active_capture: Arc::new(std::sync::Mutex::new(None)),
            };
            app.manage(ctx.clone());

            let app_handle = app.handle().clone();
            ShortcutManager::spawn_listener(move |action| {
                let app_c = app_handle.clone();
                let ctx_c = ctx.clone();
                Box::pin(async move {
                    handle_global_shortcut_trigger(app_c, ctx_c, action).await;
                })
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_status,
            commands::check_gnome_bridge,
            commands::get_settings,
            commands::update_settings,
            commands::list_microphones,
            commands::list_models,
            commands::download_model,
            commands::delete_model,
            commands::start_recording,
            commands::stop_recording,
            commands::stop_and_transcribe,
            commands::cancel_recording,
            commands::list_history,
            commands::delete_history_entry,
            commands::clear_history,
            commands::copy_text,
            commands::list_vocabulary,
            commands::add_vocabulary_entry,
            commands::toggle_vocabulary_entry,
            commands::delete_vocabulary_entry,
            commands::test_state_transition,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WhisperDesk Tauri application");
}
