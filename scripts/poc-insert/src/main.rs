use anyhow::{Context, Result};
use ashpd::desktop::remote_desktop::{DeviceType, KeyState, RemoteDesktop};
use ashpd::desktop::PersistMode;
use std::path::PathBuf;
use std::time::Duration;

// Linux evdev keycodes (from <linux/input-event-codes.h>)
const KEY_LEFTCTRL: i32 = 29;
const KEY_V: i32 = 47;

fn token_path() -> PathBuf {
    let base = std::env::var("XDG_STATE_HOME")
        .or_else(|_| std::env::var("HOME").map(|h| format!("{}/.local/state", h)))
        .unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(base).join("whisperdesk-poc-restore-token")
}

#[tokio::main]
async fn main() -> Result<()> {
    let text = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "Hello from WhisperDesk Wayland PoC!".to_string());

    // 1. Initialize GTK3 Wayland client and set clipboard
    gtk::init().context("Failed to initialize GTK (needs Wayland/X11 display)")?;
    let display = gtk::gdk::Display::default().context("No GDK display")?;
    let clipboard = gtk::Clipboard::default(&display).context("No default clipboard")?;
    clipboard.set_text(&text);
    clipboard.store();

    // Pump GTK events briefly so Wayland clipboard selection is published
    for _ in 0..10 {
        while gtk::events_pending() {
            gtk::main_iteration();
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    println!("Clipboard set to: {:?}", text);

    // 2. Authorize / restore RemoteDesktop portal session
    let saved_token = std::fs::read_to_string(token_path()).ok();
    if saved_token.is_some() {
        println!("Found saved restore_token at {:?}", token_path());
    }

    let proxy = RemoteDesktop::new().await?;
    let session = proxy.create_session().await?;

    proxy
        .select_devices(
            &session,
            DeviceType::Keyboard.into(),
            saved_token.as_deref().map(str::trim),
            PersistMode::Application,
        )
        .await?;

    println!("Starting RemoteDesktop session (approve prompt if shown)...");
    let response = proxy.start(&session, None).await?.response()?;
    if let Some(new_token) = response.restore_token() {
        if let Some(parent) = token_path().parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(token_path(), new_token)?;
        println!("Saved restore_token to {:?}", token_path());
    }

    println!("Focus a target window (e.g., Text Editor or Firefox) within 3 seconds...");
    for i in (1..=3).rev() {
        println!("  Pasting in {}...", i);
        for _ in 0..10 {
            while gtk::events_pending() {
                gtk::main_iteration();
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    // 3. Send Ctrl+V via RemoteDesktop portal
    proxy
        .notify_keyboard_keycode(&session, KEY_LEFTCTRL, KeyState::Pressed)
        .await?;
    proxy
        .notify_keyboard_keycode(&session, KEY_V, KeyState::Pressed)
        .await?;
    proxy
        .notify_keyboard_keycode(&session, KEY_V, KeyState::Released)
        .await?;
    proxy
        .notify_keyboard_keycode(&session, KEY_LEFTCTRL, KeyState::Released)
        .await?;

    // Keep GTK alive briefly so the target app can read the clipboard selection
    for _ in 0..30 {
        while gtk::events_pending() {
            gtk::main_iteration();
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    println!("Done! Sent Ctrl+V.");
    Ok(())
}

