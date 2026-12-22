mod config;
mod device;
mod platform;

use device::Device;
use std::{process::ExitCode, time::Instant};

const USAGE: &str = "\
runapk - run Android apps on your computer

  runapk open <app>        wake Android and open an app (Play Store page if not installed)
  runapk pin <app> [name]  make an icon that opens the app
  runapk install <apk...>  install an APK, or all the parts of a split APK
  runapk apps              list the apps you installed
  runapk start [--cold]    wake Android; --cold boots it fresh, like a phone restart
  runapk stop              put it to sleep, keeping everything as it was
  runapk status            is it running?
  runapk doctor            check that this computer has what RunAPK needs

<app> is a package name such as com.instagram.android, or just: instagram
Settings: .runapk/settings.ini in your home folder";

type Res<T> = Result<T, String>;

fn main() -> ExitCode {
    platform::keep_our_handles_private();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Res<()> {
    let rest = args.get(1..).unwrap_or_default();
    match (args.first().map(String::as_str), rest) {
        (Some("open"), [app]) => {
            let pkg = package(app)?;
            let d = started(false)?;
            if d.is_installed(pkg)? {
                d.launch(pkg)?;
                println!("opened {pkg}");
            } else {
                d.play_store(pkg)?;
                println!("{pkg} is not installed yet; its Play Store page is open");
            }
            d.focus();
            Ok(())
        }
        (Some("pin"), [app, name @ ..]) if name.len() < 2 => {
            let pkg = package(app)?;
            let name = file_name(name.first().unwrap_or(app))?;
            Device::find()?;
            println!("created {}", platform::pin(&device::user_home()?, pkg, name)?.display());
            Ok(())
        }
        (Some("doctor"), []) => {
            let checks = device::checkup();
            for (what, result) in &checks {
                match result {
                    Ok(found) => println!("ok    {what}: {found}"),
                    Err(fix) => println!("FIX   {what}: {fix}"),
                }
            }
            if checks.iter().all(|(_, r)| r.is_ok()) { Ok(()) } else { Err("this computer is not ready yet".into()) }
        }
        (Some("start"), []) => started(false).map(drop),
        (Some("start"), [flag]) if flag == "--cold" => started(true).map(drop),
        (Some("stop"), []) => Device::find()?.stop(),
        (Some("install"), files) if !files.is_empty() => {
            started(false)?.install(files)?;
            println!("installed");
            Ok(())
        }
        (Some("apps"), []) => {
            for app in Device::find()?.apps()? {
                println!("{app}");
            }
            Ok(())
        }
        (Some("status"), []) => {
            println!("{}", if Device::find()?.booted() { "running" } else { "stopped" });
            Ok(())
        }
        (None | Some("help" | "--help" | "-h"), _) => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(format!("I don't know that command\n\n{USAGE}")),
    }
}

fn started(cold: bool) -> Res<Device> {
    let d = Device::find()?;
    let t = Instant::now();
    if d.start(cold)? {
        println!("Android ready in {:.1}s", t.elapsed().as_secs_f32());
    }
    Ok(d)
}

/// Resolve a nickname, and refuse anything that is not a package name:
/// it ends up in a shell command inside Android.
fn package(app: &str) -> Res<&str> {
    let pkg = match app {
        "instagram" => "com.instagram.android",
        other => other,
    };
    let valid = pkg.contains('.')
        && pkg.split('.').all(|part| {
            part.starts_with(|c: char| c.is_ascii_alphabetic())
                && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
    if valid { Ok(pkg) } else { Err(format!("'{app}' is not a package name")) }
}

/// Icon names become file names, on every system.
fn file_name(name: &str) -> Res<&str> {
    let bad = |c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c);
    if name.trim().is_empty() || name.starts_with('.') || name.contains(bad) {
        return Err(format!("'{name}' can't be used as an icon name"));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::{file_name, package};

    #[test]
    fn icon_names() {
        assert_eq!(file_name("My App 2"), Ok("My App 2"));
        for bad in ["", " ", "a/b", r"..\x", "a\nExec=x"] {
            assert!(file_name(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn package_names() {
        assert_eq!(package("instagram"), Ok("com.instagram.android"));
        assert_eq!(package("org.a_b.c2"), Ok("org.a_b.c2"));
        for bad in ["", "single", "a..b", ".a.b", "a.b;reboot", "a.b c", "a.$(id)", "a.2b"] {
            assert!(package(bad).is_err(), "{bad:?} must be refused");
        }
    }
}
