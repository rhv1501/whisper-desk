//! Native Linux desktop notifications (`NotificationManager`).

use notify_rust::Notification;

pub struct NotificationManager;

impl NotificationManager {
    pub fn info(summary: &str, body: &str) {
        let s = summary.to_string();
        let b = body.to_string();
        std::thread::spawn(move || {
            if let Err(e) = Notification::new()
                .appname("WhisperDesk")
                .summary(&s)
                .body(&b)
                .timeout(3500)
                .show()
            {
                tracing::warn!("Desktop notification failed: {e}");
            }
        });
    }
}
