use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

pub const ACCELERATION_FIX: &str =
    "off. Hypervisor.framework is not available, which is normal inside a virtual machine";

pub fn sdk_folders(home: &Path) -> Vec<PathBuf> {
    vec![
        home.join("Library/Android/sdk"),
        "/opt/homebrew/share/android-commandlinetools".into(),
        "/usr/local/share/android-commandlinetools".into(),
    ]
}

/// macOS only lets one program raise another with an Accessibility permission,
/// which is too much to ask for this. A new Android window comes forward by itself.
pub fn focus(_title: &str) {}

/// Put a small app on the desktop that opens one Android app.
pub fn pin(home: &Path, pkg: &str, name: &str) -> Result<PathBuf, String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let app = home.join("Desktop").join(format!("{name}.app"));
    build(&app, &exe.to_string_lossy(), pkg).map_err(|e| format!("{}: {e}", app.display()))?;
    Ok(app)
}

fn build(app: &Path, exe: &str, pkg: &str) -> std::io::Result<()> {
    let inside = app.join("Contents");
    fs::create_dir_all(inside.join("MacOS"))?;
    fs::create_dir_all(inside.join("Resources"))?;
    fs::write(inside.join("Resources/runapk.icns"), include_bytes!("../../assets/runapk.icns"))?;
    fs::write(
        inside.join("Info.plist"),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>open</string>
<key>CFBundleIdentifier</key><string>io.github.pascalai2024.runapk.{}</string>
<key>CFBundleIconFile</key><string>runapk</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
"#,
            pkg.replace('_', "-")
        ),
    )?;
    let script = inside.join("MacOS/open");
    fs::write(&script, format!("#!/bin/sh\nexec '{}' open {pkg}\n", exe.replace('\'', r"'\''")))?;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755))
}
