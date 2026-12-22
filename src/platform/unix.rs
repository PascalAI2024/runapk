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

/// Is this process an Android emulator? Its number may belong to another program by now.
pub fn is_emulator(pid: u32) -> bool {
    Command::new("ps")
        .args(["-o", "comm=", "-p", &pid.to_string()])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("qemu-system"))
}

pub fn end(pid: u32) {
    let _ = Command::new("kill").args(["-9", &pid.to_string()]).output();
}
