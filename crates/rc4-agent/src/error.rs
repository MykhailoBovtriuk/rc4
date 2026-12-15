use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("no config directory on this system")]
    NoConfigDir,
    #[error("{}: {source}", path.display())]
    DataDir { path: PathBuf, source: io::Error },
    #[error("agent key: {0}")]
    Keys(io::Error),
    #[error("device list: {0}")]
    Devices(io::Error),
    #[error("server: {0}")]
    Server(io::Error),
    #[error("server task: {0}")]
    Task(#[from] tokio::task::JoinError),
}
