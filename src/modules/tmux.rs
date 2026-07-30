use std::process::Command;

use crate::config::{ScreenProfile, TmuxSession};
use crate::errors::EnvKnifeError;
use crate::modules::EnvModule;

/// Creates tmux sessions from a resolved screen profile (name + working directory).
pub struct TmuxModule {
    pub sessions: Vec<TmuxSession>,
}

impl TmuxModule {
    pub fn new(sessions: Vec<TmuxSession>) -> Self {
        Self { sessions }
    }

    pub fn from_profile(profile: &ScreenProfile) -> Self {
        Self::new(crate::config::resolve_profile(profile))
    }

    fn session_exists(name: &str) -> Result<bool, EnvKnifeError> {
        // Inherits parent env by default; flags passed as discrete argv elements.
        let output = Command::new("tmux")
            .arg("has-session")
            .arg("-t")
            .arg(name)
            .output()?;
        Ok(output.status.success())
    }

    fn ensure_session(session: &TmuxSession) -> Result<(), EnvKnifeError> {
        if Self::session_exists(&session.name)? {
            return Ok(());
        }

        let output = Command::new("tmux")
            .arg("new-session")
            .arg("-d")
            .arg("-s")
            .arg(&session.name)
            .arg("-c")
            .arg(&session.path)
            .output()?;

        if !output.status.success() {
            return Err(EnvKnifeError::ModuleFailure {
                module: "tmux".into(),
                code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            });
        }
        Ok(())
    }
}

impl EnvModule for TmuxModule {
    fn execute(&self) -> Result<(), EnvKnifeError> {
        for session in &self.sessions {
            Self::ensure_session(session)?;
        }
        Ok(())
    }
}
