use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub const ACCELERATION_FIX: &str =
    "off. Turn on virtualisation in the BIOS, then: sudo usermod -aG kvm $USER, and log in again";

pub fn sdk_folders(home: &Path) -> Vec<PathBuf> {
    vec![home.join("Android/Sdk"), "/opt/android-sdk".into(), "/usr/lib/android-sdk".into()]
}

/// Wayland does not let one program raise another's window, so we don't try.
pub fn focus(_title: &str) {}

/// Add an entry to the applications menu that opens one Android app.
pub fn pin(home: &Path, pkg: &str, name: &str) -> Result<PathBuf, String> {
    let share = env::var_os("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from);
    let entry = share.join(format!("applications/runapk-{pkg}.desktop"));
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let write = || {
        let icon = share.join("icons/runapk.png");
        fs::create_dir_all(share.join("applications"))?;
        fs::create_dir_all(share.join("icons"))?;
        fs::write(&icon, include_bytes!("../../assets/runapk.png"))?;
        fs::write(&entry, desktop_entry(&exe.to_string_lossy(), pkg, name, &icon))
    };
    write().map_err(|e: std::io::Error| format!("{}: {e}", entry.display()))?;
    Ok(entry)
}

fn desktop_entry(exe: &str, pkg: &str, name: &str, icon: &Path) -> String {
    // Quoting rules: https://specifications.freedesktop.org/desktop-entry-spec/latest/exec-variables.html
    let mut quoted = String::new();
    for c in exe.chars() {
        match c {
            '"' | '`' | '$' => quoted.extend(['\\', '\\', c]),
            '\\' => quoted.push_str(r"\\\\"),
            '%' => quoted.push_str("%%"),
            c => quoted.push(c),
        }
    }
    let icon = icon.display();
    format!("[Desktop Entry]\nType=Application\nName={name}\nExec=\"{quoted}\" open {pkg}\nIcon={icon}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn awkward_folder_names_stay_one_argument() {
        let entry = desktop_entry("/home/a b/100%$x/runapk", "a.b", "My App", Path::new("/i.png"));
        assert!(entry.contains("Exec=\"/home/a b/100%%\\\\$x/runapk\" open a.b\n"), "{entry}");
    }
}
