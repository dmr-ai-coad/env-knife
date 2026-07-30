use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::errors::EnvKnifeError;

/// Top-level env-knife configuration document.
#[derive(Debug, Deserialize, Serialize)]
pub struct EnvConfig {
    pub tasks: Vec<Task>,
}

/// A single environment setup step, selected by the YAML `type` field.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum Task {
    #[serde(rename = "tmux")]
    Tmux(TmuxConfig),

    #[serde(rename = "display")]
    Display(DisplayConfig),
}

/// Tmux session: windows and per-pane startup commands.
#[derive(Debug, Deserialize, Serialize)]
pub struct TmuxConfig {
    pub session: String,
    pub windows: Vec<WindowSpec>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct WindowSpec {
    pub name: String,
    /// Shell commands or paths to run in each pane.
    pub panes: Vec<String>,
}

/// Display configuration via an xrandr script and/or raw arguments.
#[derive(Debug, Deserialize, Serialize)]
pub struct DisplayConfig {
    /// Optional path to a shell script that configures displays.
    pub script: Option<String>,
    /// Optional raw xrandr argument string (e.g. "--output HDMI-1 --auto").
    pub args: Option<String>,
}

/// Load and parse a YAML config file, expanding path-like string values.
pub fn load_config(path: &Path) -> Result<EnvConfig, EnvKnifeError> {
    let raw = std::fs::read_to_string(path)?;
    let mut config: EnvConfig = serde_yaml::from_str(&raw)?;
    normalize_paths(&mut config);
    Ok(config)
}

fn expand_path(raw: &str) -> String {
    shellexpand::full(raw)
        .map(|s| s.into_owned())
        .unwrap_or_else(|_| raw.to_owned())
}

fn normalize_paths(config: &mut EnvConfig) {
    for task in &mut config.tasks {
        match task {
            Task::Tmux(tmux) => {
                for window in &mut tmux.windows {
                    for pane in &mut window.panes {
                        *pane = expand_path(pane);
                    }
                }
            }
            Task::Display(display) => {
                if let Some(script) = &mut display.script {
                    *script = expand_path(script);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_display_then_tmux() {
        let yaml = r#"
tasks:
  - type: display
    script: ~/.config/env-knife/display.sh

  - type: tmux
    session: work
    windows:
      - name: editor
        panes:
          - nvim ~/projects/env-knife
      - name: shell
        panes:
          - ""
"#;

        let config: EnvConfig = serde_yaml::from_str(yaml).expect("deserialize");
        assert_eq!(config.tasks.len(), 2);

        match &config.tasks[0] {
            Task::Display(d) => {
                assert_eq!(
                    d.script.as_deref(),
                    Some("~/.config/env-knife/display.sh")
                );
                assert!(d.args.is_none());
            }
            other => panic!("expected Display first, got {other:?}"),
        }

        match &config.tasks[1] {
            Task::Tmux(t) => {
                assert_eq!(t.session, "work");
                assert_eq!(t.windows.len(), 2);
                assert_eq!(t.windows[0].name, "editor");
                assert_eq!(t.windows[0].panes, vec!["nvim ~/projects/env-knife"]);
                assert_eq!(t.windows[1].name, "shell");
                assert_eq!(t.windows[1].panes, vec![""]);
            }
            other => panic!("expected Tmux second, got {other:?}"),
        }
    }

    #[test]
    fn normalize_expands_script_tilde() {
        let mut config: EnvConfig = serde_yaml::from_str(
            r#"
tasks:
  - type: display
    script: ~/.config/env-knife/display.sh
"#,
        )
        .expect("deserialize");

        normalize_paths(&mut config);

        match &config.tasks[0] {
            Task::Display(d) => {
                let script = d.script.as_deref().expect("script present");
                assert!(!script.starts_with('~'), "tilde should be expanded: {script}");
                assert!(script.ends_with("/.config/env-knife/display.sh"));
            }
            other => panic!("expected Display, got {other:?}"),
        }
    }
}
