//! The tools the model can call. Add one here, then register it in `agent.rs`.

mod command;
mod files;
mod path;

pub use command::run_command;
pub use files::{edit_file, list_files, read_file};
