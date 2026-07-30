use std::process::{Command, Output};

use crate::config::TmuxConfig;
use crate::errors::EnvKnifeError;
use crate::modules::EnvModule;

/// Drives tmux session / window / pane setup from a parsed [`TmuxConfig`].
pub struct TmuxModule {
    pub config: TmuxConfig,
}

impl TmuxModule {
    pub fn new(config: TmuxConfig) -> Self {
        Self { config }
    }

    /// Run `tmux` with discrete argv elements. Inherits the parent environment
    /// (no `.env_clear()`); never shells out via `sh -c`.
    fn tmux(args: &[&str]) -> Result<Output, EnvKnifeError> {
        let output = Command::new("tmux").args(args).output()?;

        if !output.status.success() {
            return Err(EnvKnifeError::ModuleFailure {
                module: "tmux".into(),
                code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            });
        }
        Ok(output)
    }

    fn session_exists(&self) -> Result<bool, EnvKnifeError> {
        let output = Command::new("tmux")
            .arg("has-session")
            .arg("-t")
            .arg(&self.config.session)
            .output()?;
        Ok(output.status.success())
    }

    fn ensure_session(&self) -> Result<bool, EnvKnifeError> {
        if self.session_exists()? {
            return Ok(false);
        }

        let first_window = self
            .config
            .windows
            .first()
            .map(|w| w.name.as_str())
            .unwrap_or("main");

        Self::tmux(&[
            "new-session",
            "-d",
            "-s",
            &self.config.session,
            "-n",
            first_window,
        ])?;

        Ok(true)
    }

    fn ensure_windows_and_panes(&self) -> Result<(), EnvKnifeError> {
        let session = self.config.session.as_str();

        for (win_idx, window) in self.config.windows.iter().enumerate() {
            let target_window = format!("{session}:{}", window.name);

            if win_idx > 0 {
                Self::tmux(&["new-window", "-t", session, "-n", &window.name])?;
            }

            // Pane 0 already exists; split once per additional pane entry.
            for _ in window.panes.iter().skip(1) {
                Self::tmux(&["split-window", "-t", &target_window])?;
            }

            if window.panes.len() > 1 {
                Self::tmux(&["select-layout", "-t", &target_window, "tiled"])?;
            }

            for (pane_idx, command) in window.panes.iter().enumerate() {
                if command.is_empty() {
                    continue;
                }
                let target_pane = format!("{target_window}.{pane_idx}");
                let output = Command::new("tmux")
                    .arg("send-keys")
                    .arg("-t")
                    .arg(&target_pane)
                    .arg(command)
                    .arg("C-m")
                    .output()?;

                if !output.status.success() {
                    return Err(EnvKnifeError::ModuleFailure {
                        module: "tmux".into(),
                        code: output.status.code(),
                        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                    });
                }
            }
        }

        Ok(())
    }
}

impl EnvModule for TmuxModule {
    fn execute(&self) -> Result<(), EnvKnifeError> {
        let created = self.ensure_session()?;
        // Session already present: leave it alone (create-if-missing).
        if !created {
            return Ok(());
        }
        self.ensure_windows_and_panes()?;
        Ok(())
    }
}
