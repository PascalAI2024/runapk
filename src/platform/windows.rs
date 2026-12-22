use std::{
    env, fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub const EXE: &str = ".exe";
pub const ACCELERATION_FIX: &str = "off. Turn on 'Windows Hypervisor Platform' in Windows Features, then restart";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetStdHandle(which: u32) -> isize;
    fn SetHandleInformation(handle: isize, mask: u32, flags: u32) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> isize;
    fn IsIconic(window: isize) -> i32;
    fn ShowWindow(window: isize, command: i32) -> i32;
    fn SetForegroundWindow(window: isize) -> i32;
}

/// Without this the emulator inherits our stdout, and any program reading our
/// output waits until Android shuts down.
pub fn keep_our_handles_private() {
    const HANDLE_FLAG_INHERIT: u32 = 1;
    for which in [-10i32, -11, -12] {
        // SAFETY: plain Win32 calls; an invalid handle only makes them return an error.
        unsafe { SetHandleInformation(GetStdHandle(which as u32), HANDLE_FLAG_INHERIT, 0) };
    }
}

/// A command that runs without flashing up a console window.
pub fn quiet(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Keep Ctrl+C in our terminal from reaching Android.
pub fn detach(cmd: &mut Command) {
    cmd.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
}

/// Is this process an Android emulator? Its number may belong to another program by now.
pub fn is_emulator(pid: u32) -> bool {
    quiet(Path::new("tasklist"))
        .args(["/NH", "/FI", &format!("PID eq {pid}"), "/FI", "IMAGENAME eq qemu-system*"])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("qemu-system"))
}

pub fn end(pid: u32) {
    let _ = quiet(Path::new("taskkill")).args(["/F", "/PID", &pid.to_string()]).output();
}

pub fn sdk_folders(home: &Path) -> Vec<PathBuf> {
    vec![home.join("AppData/Local/Android/Sdk"), "C:/Android/sdk".into()]
}

/// Bring a window forward by its exact title, if there is one.
pub fn focus(title: &str) {
    const SW_RESTORE: i32 = 9;
    let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
    // SAFETY: `wide` is NUL-terminated and outlives the call; a null class matches any window.
    unsafe {
        let window = FindWindowW(std::ptr::null(), wide.as_ptr());
        if window == 0 {
            return;
        }
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
}

/// Put a shortcut on the desktop that opens one Android app.
pub fn pin(home: &Path, pkg: &str, name: &str) -> Result<PathBuf, String> {
    let icon = home.join(".runapk").join("runapk.ico");
    fs::write(&icon, include_bytes!("../../assets/runapk.ico")).map_err(|e| format!("{}: {e}", icon.display()))?;
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    // Values travel as environment variables, so none of them is parsed as script.
    let script = "$ErrorActionPreference = 'Stop'
        [Console]::OutputEncoding = [Text.Encoding]::UTF8
        $file = Join-Path ([Environment]::GetFolderPath('Desktop')) ($env:RUNAPK_NAME + '.lnk')
        $link = (New-Object -ComObject WScript.Shell).CreateShortcut($file)
        $link.TargetPath = $env:RUNAPK_EXE
        $link.Arguments = 'open ' + $env:RUNAPK_PKG
        $link.IconLocation = $env:RUNAPK_ICON
        $link.WindowStyle = 7
        $link.Save()
        $file";
    let out = quiet(Path::new("powershell.exe"))
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("RUNAPK_NAME", name)
        .env("RUNAPK_EXE", exe)
        .env("RUNAPK_PKG", pkg)
        .env("RUNAPK_ICON", icon)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("powershell: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().into())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().into())
    }
}
