//! System-wide text insertion (`TextInsertionService`).

use crate::error::WhisperDeskError;
use crate::services::notifications::NotificationManager;
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertionOutcome {
    AutoPasted,
    ClipboardOnly,
}

impl InsertionOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AutoPasted => "auto_paste",
            Self::ClipboardOnly => "clipboard",
        }
    }
}

pub struct TextInsertionService;

impl TextInsertionService {
    pub fn write_clipboard(app: &AppHandle, text: &str) -> Result<(), WhisperDeskError> {
        app.clipboard()
            .write_text(text.to_string())
            .map_err(|e| WhisperDeskError::Audio(format!("Clipboard write failed: {e}")))
    }

    pub async fn insert_text(
        app: &AppHandle,
        text: &str,
        auto_paste: bool,
        paste_with_shift: bool,
    ) -> Result<InsertionOutcome, WhisperDeskError> {
        if text.trim().is_empty() {
            return Ok(InsertionOutcome::ClipboardOnly);
        }

        Self::write_clipboard(app, text)?;

        if !auto_paste {
            NotificationManager::info("Copied to Clipboard", "Press Ctrl+V to paste dictated text.");
            return Ok(InsertionOutcome::ClipboardOnly);
        }

        match trigger_os_paste(paste_with_shift).await {
            Ok(()) => Ok(InsertionOutcome::AutoPasted),
            Err(err) => {
                tracing::warn!("Auto-paste unavailable ({err}); falling back to clipboard");
                NotificationManager::info(
                    "Copied to Clipboard",
                    "Auto-paste unavailable — press Ctrl+V to paste.",
                );
                Ok(InsertionOutcome::ClipboardOnly)
            }
        }
    }
}

#[cfg(target_os = "linux")]
async fn trigger_os_paste(use_shift: bool) -> Result<(), String> {
    use ashpd::desktop::remote_desktop::{DeviceType, KeyState, RemoteDesktop};
    use ashpd::desktop::PersistMode;
    use directories::ProjectDirs;
    use std::path::PathBuf;

    const KEY_LEFTCTRL: i32 = 29;
    const KEY_LEFTSHIFT: i32 = 42;
    const KEY_V: i32 = 47;

    fn token_path() -> Option<PathBuf> {
        ProjectDirs::from("org", "whisperdesk", "WhisperDesk").map(|d| {
            d.state_dir()
                .unwrap_or_else(|| d.data_local_dir())
                .join("remote_desktop_token")
        })
    }

    let saved_token = token_path().and_then(|p| {
        std::fs::read_to_string(p)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    });

    let proxy = RemoteDesktop::new().await.map_err(|e| e.to_string())?;
    let session = proxy.create_session().await.map_err(|e| e.to_string())?;

    proxy
        .select_devices(
            &session,
            DeviceType::Keyboard.into(),
            saved_token.as_deref(),
            PersistMode::Application,
        )
        .await
        .map_err(|e| e.to_string())?;

    let response = proxy
        .start(&session, None)
        .await
        .map_err(|e| e.to_string())?
        .response()
        .map_err(|e| e.to_string())?;

    if let Some(new_token) = response.restore_token() {
        if let Some(path) = token_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if std::fs::write(&path, new_token).is_ok() {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
            }
        }
    }

    tokio::time::sleep(std::time::Duration::from_millis(60)).await;

    proxy
        .notify_keyboard_keycode(&session, KEY_LEFTCTRL, KeyState::Pressed)
        .await
        .map_err(|e| format!("Ctrl press failed: {e}"))?;
    if use_shift {
        proxy
            .notify_keyboard_keycode(&session, KEY_LEFTSHIFT, KeyState::Pressed)
            .await
            .map_err(|e| format!("Shift press failed: {e}"))?;
    }
    tokio::time::sleep(std::time::Duration::from_millis(15)).await;
    proxy
        .notify_keyboard_keycode(&session, KEY_V, KeyState::Pressed)
        .await
        .map_err(|e| format!("V press failed: {e}"))?;
    tokio::time::sleep(std::time::Duration::from_millis(15)).await;
    proxy
        .notify_keyboard_keycode(&session, KEY_V, KeyState::Released)
        .await
        .map_err(|e| format!("V release failed: {e}"))?;
    if use_shift {
        proxy
            .notify_keyboard_keycode(&session, KEY_LEFTSHIFT, KeyState::Released)
            .await
            .map_err(|e| format!("Shift release failed: {e}"))?;
    }
    proxy
        .notify_keyboard_keycode(&session, KEY_LEFTCTRL, KeyState::Released)
        .await
        .map_err(|e| format!("Ctrl release failed: {e}"))?;

    tracing::info!("RemoteDesktop Ctrl+V paste sent");
    Ok(())
}

#[cfg(target_os = "windows")]
async fn trigger_os_paste(use_shift: bool) -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL,
        VK_SHIFT, VK_V,
    };

    tokio::time::sleep(std::time::Duration::from_millis(40)).await;

    let mut inputs: Vec<INPUT> = Vec::with_capacity(6);
    let make_key = |vk: u16, flags: u32| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    inputs.push(make_key(VK_CONTROL, 0));
    if use_shift {
        inputs.push(make_key(VK_SHIFT, 0));
    }
    inputs.push(make_key(VK_V, 0));
    inputs.push(make_key(VK_V, KEYEVENTF_KEYUP));
    if use_shift {
        inputs.push(make_key(VK_SHIFT, KEYEVENTF_KEYUP));
    }
    inputs.push(make_key(VK_CONTROL, KEYEVENTF_KEYUP));

    // SAFETY: `inputs` is a contiguous initialized array of `INPUT` structs passed to Win32 `SendInput`.
    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    if sent == 0 {
        return Err("Win32 SendInput returned 0".into());
    }
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
async fn trigger_os_paste(_use_shift: bool) -> Result<(), String> {
    Err("Auto-paste not implemented on this OS".into())
}
