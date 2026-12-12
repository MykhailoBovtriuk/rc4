#![forbid(unsafe_code)]

mod agent;
mod config;
mod error;
pub mod mdns;

pub use agent::{Agent, PairLink, current_os};
pub use config::{AgentConfig, default_data_dir, host_name};
pub use error::AgentError;
