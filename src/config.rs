use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::errors::EnvKnifeError;

/// Top-level document matching `screen:` (+ optional `monitor:`).
#[derive(Debug, Deserialize, Serialize)]
pub struct EnvConfig {
    pub screen: BTreeMap<String, ScreenProfile>,
    #[serde(default)]
    pub monitor: BTreeMap<String, String>,
}

/// One profile under `screen` (e.g. `dmr`, `stest`).
/// Map: session name → raw path string from YAML.
pub type ScreenProfile = BTreeMap<String, String>;

/// One concrete tmux session after path normalization.
#[derive(Debug, Clone)]
pub struct TmuxSession {
    pub name: String,
    pub path: PathBuf,
}

/// Load and parse a YAML config file (`screen` / `monitor` shape).
pub fn load_config(path: &Path) -> Result<EnvConfig, EnvKnifeError> {
    let raw = std::fs::read_to_string(path)?;
    let config: EnvConfig = serde_yaml::from_str(&raw)?;
    Ok(config)
}

/// Look up `screen.<name>`.
pub fn get_profile<'a>(
    config: &'a EnvConfig,
    name: &str,
) -> Result<&'a ScreenProfile, EnvKnifeError> {
    config
        .screen
        .get(name)
        .ok_or_else(|| EnvKnifeError::Config(format!("unknown screen profile: {name}")))
}

/// Resolve all sessions in one profile to absolute paths under `$HOME` when relative.
pub fn resolve_profile(profile: &ScreenProfile) -> Vec<TmuxSession> {
    profile
        .iter()
        .map(|(name, raw)| TmuxSession {
            name: name.clone(),
            path: resolve_session_path(raw),
        })
        .collect()
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .expect("HOME must be set")
}

fn resolve_session_path(raw: &str) -> PathBuf {
    let expanded = shellexpand::full(raw)
        .map(|s| s.into_owned())
        .unwrap_or_else(|_| raw.to_owned());
    let path = PathBuf::from(expanded);
    if path.is_absolute() {
        path
    } else {
        home_dir().join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMOL_CFG: &str = include_str!("../../examples/smol-cfg.yaml");
    const OLD_CFG: &str = include_str!("../../examples/old-cfg.yaml");

    #[test]
    fn parses_smol_cfg() {
        let config: EnvConfig = serde_yaml::from_str(SMOL_CFG).expect("deserialize smol");
        assert_eq!(config.screen["dmr"]["ai"], "eai");
        assert_eq!(config.screen["dmr"]["devops"], "code/devops");
        assert_eq!(config.screen["stest"]["env"], ".");
        assert!(config.monitor.is_empty());
    }

    #[test]
    fn parses_old_cfg_with_monitor_and_dotted_keys() {
        let config: EnvConfig = serde_yaml::from_str(OLD_CFG).expect("deserialize old");
        assert!(config.screen["dmr"].contains_key("job.search"));
        assert_eq!(config.screen["test"]["golang"], "/home/dmr/code/go");
        assert_eq!(config.monitor["work"], "2x-w-lg.sh");
        assert_eq!(config.monitor["off"], "justlap-chain.sh");
    }

    #[test]
    fn resolve_relative_joins_home() {
        let home = home_dir();
        assert_eq!(resolve_session_path("eai"), home.join("eai"));
        assert_eq!(
            resolve_session_path("code/devops"),
            home.join("code/devops")
        );
        assert_eq!(resolve_session_path("."), home.join("."));
    }

    #[test]
    fn resolve_absolute_unchanged() {
        let abs = "/home/dmr/code/go";
        assert_eq!(resolve_session_path(abs), PathBuf::from(abs));
    }

    #[test]
    fn resolve_profile_dmr_sessions() {
        let config: EnvConfig = serde_yaml::from_str(SMOL_CFG).unwrap();
        let sessions = resolve_profile(&config.screen["dmr"]);
        let home = home_dir();
        let by_name: BTreeMap<_, _> = sessions
            .into_iter()
            .map(|s| (s.name, s.path))
            .collect();
        assert_eq!(by_name["ai"], home.join("eai"));
        assert_eq!(by_name["code"], home.join("code"));
        assert_eq!(by_name["devops"], home.join("code/devops"));
    }

    #[test]
    fn load_config_reads_example_files() {
        let smol = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/smol-cfg.yaml");
        let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/old-cfg.yaml");
        let smol_cfg = load_config(&smol).expect("load smol");
        let old_cfg = load_config(&old).expect("load old");
        assert!(smol_cfg.screen.contains_key("dmr"));
        assert!(old_cfg.monitor.contains_key("apt"));
    }
}

#[cfg(test)]
mod debug_keys {
    use super::*;
    #[test]
    fn dump_job_keys() {
        let config: EnvConfig = serde_yaml::from_str(tests::OLD_CFG).unwrap();
        for k in config.screen["dmr"].keys() {
            if k.contains("job") || k.contains("search") {
                eprintln!("KEY={k:?}");
            }
        }
    }
}
