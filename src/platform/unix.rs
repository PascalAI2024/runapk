//! Shared by macOS and Linux.
use std::{os::unix::process::CommandExt, path::Path, process::Command};

pub const EXE: &str = "";

/// Unix closes our handles in child processes for us.
pub fn keep_our_handles_private() {}

/// A command that runs without showing anything of its own.
pub fn quiet(program: &Path) -> Command {
    Command::new(program)
}

/// Keep Ctrl+C in our terminal from reaching Android.
pub fn detach(cmd: &mut Command) {
    cmd.process_group(0);
}
