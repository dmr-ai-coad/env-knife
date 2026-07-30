pub mod tmux;

/// Core execution interface for environment automation modules.
pub trait EnvModule {
    fn execute(&self) -> Result<(), crate::errors::EnvKnifeError>;
}
