//! Global shortcut abstraction (`ShortcutManager`).

use std::future::Future;
use std::pin::Pin;

pub struct ShortcutManager;

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use futures_util::StreamExt;
    use zbus::{proxy, Connection};

    #[proxy(
        interface = "org.whisperdesk.GnomeBridge",
        default_service = "org.whisperdesk.GnomeBridge",
        default_path = "/org/whisperdesk/GnomeBridge"
    )]
    trait GnomeBridge {
        fn ping(&self) -> zbus::Result<String>;

        #[zbus(signal)]
        fn shortcut_triggered(&self, action: &str) -> zbus::Result<()>;
    }

    pub async fn check_bridge() -> bool {
        let Ok(conn) = Connection::session().await else {
            return false;
        };
        let Ok(proxy) = GnomeBridgeProxy::new(&conn).await else {
            return false;
        };
        proxy.ping().await.is_ok()
    }

    pub fn spawn_listener<F>(on_trigger: F)
    where
        F: Fn(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync + 'static,
    {
        tauri::async_runtime::spawn(async move {
            loop {
                match listen_loop(&on_trigger).await {
                    Ok(()) => break,
                    Err(e) => {
                        tracing::debug!("GNOME shortcut D-Bus listener waiting/retrying: {e}");
                        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                    }
                }
            }
        });
    }

    async fn listen_loop<F>(on_trigger: &F) -> Result<(), zbus::Error>
    where
        F: Fn(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync,
    {
        let conn = Connection::session().await?;
        let proxy = GnomeBridgeProxy::new(&conn).await?;
        let mut stream = proxy.receive_shortcut_triggered().await?;

        while let Some(signal) = stream.next().await {
            if let Ok(args) = signal.args() {
                let action = args.action().to_string();
                on_trigger(action).await;
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

    pub async fn check_bridge() -> bool {
        true
    }

    pub fn spawn_listener<F>(on_trigger: F)
    where
        F: Fn(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync + 'static,
    {
        std::thread::spawn(move || {
            let Ok(manager) = GlobalHotKeyManager::new() else {
                tracing::error!("Failed to initialize Windows GlobalHotKeyManager");
                return;
            };
            // Ctrl + Alt + D on Windows
            let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyD);
            if let Err(e) = manager.register(hotkey) {
                tracing::error!("Failed to register Ctrl+Alt+D hotkey: {e}");
                return;
            }

            let receiver = GlobalHotKeyEvent::receiver();
            loop {
                if let Ok(event) = receiver.recv() {
                    if event.id == hotkey.id() && event.state == HotKeyState::Pressed {
                        tauri::async_runtime::block_on(on_trigger("toggle".to_string()));
                    }
                }
            }
        });
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
mod platform {
    use super::*;

    pub async fn check_bridge() -> bool {
        false
    }

    pub fn spawn_listener<F>(_on_trigger: F)
    where
        F: Fn(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync + 'static,
    {
    }
}

impl ShortcutManager {
    pub async fn check_gnome_bridge() -> bool {
        platform::check_bridge().await
    }

    pub fn spawn_listener<F>(on_trigger: F)
    where
        F: Fn(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync + 'static,
    {
        platform::spawn_listener(on_trigger);
    }
}
