use crate::error::WhisperDeskError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppState {
    Initializing,
    Idle,
    Recording,
    Paused,
    Processing,
    Inserting,
    Cancelled,
    Error,
}

impl std::fmt::Display for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::Initializing => "INITIALIZING",
            Self::Idle => "IDLE",
            Self::Recording => "RECORDING",
            Self::Paused => "PAUSED",
            Self::Processing => "PROCESSING",
            Self::Inserting => "INSERTING",
            Self::Cancelled => "CANCELLED",
            Self::Error => "ERROR",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    pub os: String,
    pub desktop: String,
    pub session_type: String,
}

impl PlatformInfo {
    pub fn detect() -> Self {
        Self {
            os: std::env::consts::OS.to_string(),
            desktop: std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown".into()),
            session_type: std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatusSnapshot {
    pub state: AppState,
    pub active_session_id: Option<String>,
    pub last_error: Option<String>,
    pub db_ready: bool,
    pub platform: PlatformInfo,
}

pub struct StateMachine {
    state: AppState,
    active_session_id: Option<Uuid>,
    last_error: Option<String>,
    db_ready: bool,
    platform: PlatformInfo,
}

impl Default for StateMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl StateMachine {
    pub fn new() -> Self {
        Self {
            state: AppState::Initializing,
            active_session_id: None,
            last_error: None,
            db_ready: false,
            platform: PlatformInfo::detect(),
        }
    }

    pub fn mark_ready(&mut self) {
        self.db_ready = true;
        if self.state == AppState::Initializing {
            self.state = AppState::Idle;
        }
    }

    pub fn start_recording(&mut self) -> Result<Uuid, WhisperDeskError> {
        if let Some(existing) = self.active_session_id {
            return Err(WhisperDeskError::ConcurrentSession(existing.to_string()));
        }
        if self.state != AppState::Idle {
            return Err(WhisperDeskError::InvalidStateTransition {
                from: self.state.to_string(),
                action: "start_recording".into(),
            });
        }
        let session_id = Uuid::new_v4();
        self.active_session_id = Some(session_id);
        self.last_error = None;
        self.state = AppState::Recording;
        Ok(session_id)
    }

    pub fn stop_recording(&mut self) -> Result<(), WhisperDeskError> {
        if !matches!(self.state, AppState::Recording | AppState::Paused) {
            return Err(WhisperDeskError::InvalidStateTransition {
                from: self.state.to_string(),
                action: "stop_recording".into(),
            });
        }
        self.state = AppState::Processing;
        Ok(())
    }

    pub fn finish_processing_and_insert(&mut self) -> Result<(), WhisperDeskError> {
        if self.state != AppState::Processing {
            return Err(WhisperDeskError::InvalidStateTransition {
                from: self.state.to_string(),
                action: "insert".into(),
            });
        }
        self.state = AppState::Inserting;
        Ok(())
    }

    pub fn complete_session(&mut self) -> Result<(), WhisperDeskError> {
        if self.state != AppState::Inserting {
            return Err(WhisperDeskError::InvalidStateTransition {
                from: self.state.to_string(),
                action: "complete".into(),
            });
        }
        self.active_session_id = None;
        self.state = AppState::Idle;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), WhisperDeskError> {
        if matches!(self.state, AppState::Initializing | AppState::Idle) {
            return Err(WhisperDeskError::InvalidStateTransition {
                from: self.state.to_string(),
                action: "cancel".into(),
            });
        }
        self.active_session_id = None;
        self.state = AppState::Cancelled;
        Ok(())
    }

    pub fn reset_to_idle(&mut self) {
        self.active_session_id = None;
        self.last_error = None;
        self.state = AppState::Idle;
    }

    pub fn snapshot(&self) -> AppStatusSnapshot {
        AppStatusSnapshot {
            state: self.state,
            active_session_id: self.active_session_id.map(|id| id.to_string()),
            last_error: self.last_error.clone(),
            db_ready: self.db_ready,
            platform: self.platform.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prevents_concurrent_recording_sessions() {
        let mut sm = StateMachine::new();
        sm.mark_ready();
        let first = sm.start_recording().expect("first session starts");
        let err = sm.start_recording().expect_err("second session must fail");
        assert!(matches!(err, WhisperDeskError::ConcurrentSession(id) if id == first.to_string()));
    }

    #[test]
    fn enforces_valid_lifecycle() {
        let mut sm = StateMachine::new();
        sm.mark_ready();
        sm.start_recording().unwrap();
        sm.stop_recording().unwrap();
        sm.finish_processing_and_insert().unwrap();
        sm.complete_session().unwrap();
        assert_eq!(sm.snapshot().state, AppState::Idle);
        assert!(sm.snapshot().active_session_id.is_none());
    }
}

