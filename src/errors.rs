use std::fmt;

/// Central error type for env-knife.
///
/// Designed to be extended with new variants as additional automation
/// modules are added (e.g. network, display, session managers).
#[derive(Debug)]
pub enum EnvKnifeError {
    /// Wraps any file-system I/O failure.
    Io(std::io::Error),

    /// Wraps a YAML structural or syntax parse failure.
    Yaml(serde_yaml::Error),

    /// Invalid or incomplete configuration (e.g. unknown screen profile).
    Config(String),

    /// A system command (e.g. tmux, xrandr) either failed to spawn or
    /// exited with a non-zero status.
    ModuleFailure {
        module: String,
        code: Option<i32>,
        stderr: String,
    },
}

// ---------------------------------------------------------------------------
// Display — clean, human-readable terminal output
// ---------------------------------------------------------------------------

impl fmt::Display for EnvKnifeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EnvKnifeError::Io(source) => write!(f, "I/O error: {source}"),
            EnvKnifeError::Yaml(source) => write!(f, "YAML error: {source}"),
            EnvKnifeError::Config(msg) => write!(f, "Config error: {msg}"),
            EnvKnifeError::ModuleFailure { module, code, stderr } => {
                write!(
                    f,
                    "Module '{module}' failed (exit {code:?}): {stderr}"
                )
            }
        }
    }
}

// ---------------------------------------------------------------------------
// std::error::Error
// ---------------------------------------------------------------------------

impl std::error::Error for EnvKnifeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EnvKnifeError::Io(e) => Some(e),
            EnvKnifeError::Yaml(e) => Some(e),
            EnvKnifeError::Config(_) | EnvKnifeError::ModuleFailure { .. } => None,
        }
    }
}

// ---------------------------------------------------------------------------
// From conversions — enables the `?` operator in calling code
// ---------------------------------------------------------------------------

impl From<std::io::Error> for EnvKnifeError {
    fn from(e: std::io::Error) -> Self {
        EnvKnifeError::Io(e)
    }
}

impl From<serde_yaml::Error> for EnvKnifeError {
    fn from(e: serde_yaml::Error) -> Self {
        EnvKnifeError::Yaml(e)
    }
}
