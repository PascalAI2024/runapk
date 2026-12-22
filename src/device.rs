//! The running Android device: Google's emulator plus adb.
use crate::{
    config::{Settings, sync_avd},
    platform::{self, ABI, EXE},
};
use std::{
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::mpsc,
    thread::{self, sleep},
    time::{Duration, Instant},
};

type Res<T> = Result<T, String>;

const NAME: &str = "runapk";
const IMAGE_KIND: &str = "google_apis_playstore";

/// A healthy phone answers in well under a second.
const QUICK: Duration = Duration::from_secs(5);
const SLOW: Duration = Duration::from_secs(60);
/// Waking takes about 5 s. Past this, the saved state is stuck and a full start is quicker.
const WAKE: Duration = Duration::from_secs(25);
const INSTALL: Duration = Duration::from_secs(900);

#[derive(PartialEq)]
enum State {
    Off,
    Starting,
    /// Connected, but a question to Android never comes back.
    Silent,
    Ready,
}

pub struct Device {
    sdk: PathBuf,
    home: PathBuf,
    settings: Settings,
    port: u32,
}

impl Device {
    pub fn find() -> Res<Self> {
        let sdk = find_sdk()?;
        let home = user_home()?.join(".runapk");
        fs::create_dir_all(&home).map_err(|e| format!("{}: {e}", home.display()))?;
        let settings = Settings::load(&home.join("settings.ini")).map_err(|e| format!("settings.ini: {e}"))?;
        let port = settings.number("console_port")?;
        if !(5554..=5682).contains(&port) || port % 2 != 0 {
            return Err("settings.ini: console_port must be an even number from 5554 to 5682".into());
        }
        Ok(Self { sdk, home, settings, port })
    }

    /// Returns false when Android was already running. `cold` ignores the saved state.
    pub fn start(&self, cold: bool) -> Res<bool> {
        let mut child = match self.state() {
            State::Ready => return Ok(false),
            State::Off => Some(self.spawn(cold)?),
            State::Starting | State::Silent => None,
        };
        let deadline = Instant::now() + Duration::from_secs(self.settings.number("boot_timeout_s")?.into());
        let waking = !cold && self.avd().join("snapshots/default_boot/snapshot.pb").is_file();
        let began = Instant::now();
        let mut silent = 0;
        loop {
            match self.state() {
                State::Ready => {
                    self.join_wifi();
                    return Ok(true);
                }
                State::Silent => silent += 1,
                State::Off | State::Starting => silent = 0,
            }
            if !cold && (silent == 4 || waking && began.elapsed() > WAKE) {
                println!("the phone is not responding, restarting it");
                self.shut_down()?;
                return self.start(true);
            }
            if let Some(status) = child.as_mut().and_then(|c| c.try_wait().ok().flatten()) {
                return Err(format!("the emulator quit ({status})\n{}", tail(&self.log_path())));
            }
            if Instant::now() > deadline {
                return Err(format!("Android did not finish starting in time\n{}", tail(&self.log_path())));
            }
            sleep(Duration::from_millis(250));
        }
    }

    fn spawn(&self, cold: bool) -> Res<Child> {
        let (image, api) = find_image(&self.sdk)?;
        let avds = self.home.join("avd");
        sync_avd(&avds, NAME, &image, &api, &self.settings).map_err(|e| format!("device files: {e}"))?;
        let log = fs::File::create(self.log_path()).map_err(|e| format!("{}: {e}", self.log_path().display()))?;
        let mut emulator = platform::quiet(&tool(&self.sdk, "emulator/emulator"));
        platform::detach(&mut emulator);
        emulator
            .args(["-avd", NAME, "-port", &self.port.to_string(), "-gpu", self.settings.get("gpu")])
            .args(["-no-boot-anim", "-no-metrics", "-crash-report-mode", "never"])
            .args(cold.then_some("-no-snapshot-load"))
            .args(env::var_os("RUNAPK_HEADLESS").map(|_| "-no-window"))
            .env("ANDROID_AVD_HOME", &avds)
            .env("ANDROID_SDK_ROOT", &self.sdk)
            .env("ANDROID_HOME", &self.sdk)
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(|e| e.to_string())?)
            .stderr(log)
            .spawn()
            .map_err(|e| format!("could not start the emulator: {e}"))
    }

    /// The emulator's own network. After a full start Android may not join it by itself and would stay
    /// on pretend mobile data, where the Play Store can hold back downloads.
    fn join_wifi(&self) {
        let join = "cmd wifi status | grep -q 'connected to' || cmd wifi connect-network AndroidWifi open";
        let _ = self.adb_within(QUICK, &["shell", join]);
    }

    fn avd(&self) -> PathBuf {
        self.home.join("avd").join(format!("{NAME}.avd"))
    }

    /// The emulator's process, from its own lock: a file, or on Windows a folder with the file in it.
    fn process(&self) -> Option<u32> {
        let lock = self.avd().join("hardware-qemu.ini.lock");
        let text = fs::read_to_string(&lock).or_else(|_| fs::read_to_string(lock.join("pid"))).ok()?;
        text.trim_matches(|c: char| !c.is_ascii_digit()).parse().ok().filter(|&pid| platform::is_emulator(pid))
    }

    fn log_path(&self) -> PathBuf {
        self.home.join("emulator.log")
    }

    pub fn stop(&self) -> Res<()> {
        if self.state() == State::Off {
            println!("already stopped");
            return Ok(());
        }
        self.shut_down()?;
        println!("stopped");
        Ok(())
    }

    fn shut_down(&self) -> Res<()> {
        // Asked nicely, the emulator saves the phone's state first. A stuck one never answers.
        let asked = matches!(self.adb_within(3 * QUICK, &["emu", "kill"]), Ok(Some(_)));
        let deadline = Instant::now() + if asked { SLOW } else { Duration::ZERO };
        loop {
            let process = self.process();
            if process.is_none() && !self.online() {
                return Ok(());
            }
            if Instant::now() > deadline {
                process.into_iter().for_each(platform::end);
            }
            if Instant::now() > deadline + QUICK {
                return Err("the emulator will not stop".into());
            }
            sleep(Duration::from_millis(250));
        }
    }

    pub fn status(&self) -> &'static str {
        match self.state() {
            State::Off => "stopped",
            State::Starting => "starting",
            State::Silent => "not responding",
            State::Ready => "running",
        }
    }

    fn state(&self) -> State {
        if !self.online() {
            return if self.process().is_some() { State::Starting } else { State::Off };
        }
        // The property alone is not enough: a phone that woke up badly still has it set.
        match self.adb_within(QUICK, &["shell", "getprop sys.boot_completed && service check package"]) {
            Ok(None) => State::Silent,
            Ok(Some(out)) if out.starts_with('1') && out.contains("package: found") => State::Ready,
            _ => State::Starting,
        }
    }

    fn online(&self) -> bool {
        matches!(self.adb_within(SLOW, &["get-state"]), Ok(Some(_)))
    }

    pub fn is_installed(&self, pkg: &str) -> Res<bool> {
        let out = self.adb(&["shell", &format!("pm list packages {pkg}")])?;
        Ok(has_package(&out, pkg))
    }

    pub fn apps(&self) -> Res<Vec<String>> {
        let out = self.adb(&["shell", "pm list packages -3"])?;
        Ok(out.lines().filter_map(|l| l.trim().strip_prefix("package:")).map(String::from).collect())
    }

    pub fn install(&self, files: &[String]) -> Res<()> {
        let mut args = vec![if files.len() == 1 { "install" } else { "install-multiple" }, "-r"];
        args.extend(files.iter().map(String::as_str));
        self.adb_within(INSTALL, &args)?.map(drop).ok_or_else(|| "the install did not finish".into())
    }

    /// Bring the Android window forward (it may be minimised or behind others).
    pub fn focus(&self) {
        platform::focus(&format!("Android Emulator - {NAME}:{}", self.port));
    }

    pub fn launch(&self, pkg: &str) -> Res<()> {
        self.activity(&format!(
            "am start -n $(cmd package resolve-activity --brief -c android.intent.category.LAUNCHER {pkg} | tail -n 1)"
        ))
    }

    pub fn play_store(&self, pkg: &str) -> Res<()> {
        self.activity(&format!(
            "am start -a android.intent.action.VIEW -d market://details?id={pkg} com.android.vending"
        ))
    }

    /// `am start` can report a failure and still exit 0.
    fn activity(&self, cmd: &str) -> Res<()> {
        let out = self.adb(&["shell", &format!("{cmd} 2>&1")])?;
        if out.contains("Error") { Err(out.trim().into()) } else { Ok(()) }
    }

    fn adb(&self, args: &[&str]) -> Res<String> {
        self.adb_within(SLOW, args)?
            .ok_or_else(|| "the phone is not responding. Try: runapk stop, then runapk start --cold".into())
    }

    /// `Ok(None)` means adb was still waiting for the phone when time ran out.
    fn adb_within(&self, limit: Duration, args: &[&str]) -> Res<Option<String>> {
        let mut child = platform::quiet(&tool(&self.sdk, "platform-tools/adb"))
            .args(["-s", &format!("emulator-{}", self.port)])
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("adb: {e}"))?;
        let (Some(mut stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
            return Err("adb: no output".into());
        };
        let (done, finished) = mpsc::channel();
        thread::spawn(move || {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let _ = stdout.read_to_end(&mut out);
            let _ = stderr.read_to_end(&mut err);
            let _ = done.send((out, err));
        });
        let Ok((out, err)) = finished.recv_timeout(limit) else {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        };
        let status = child.wait().map_err(|e| format!("adb: {e}"))?;
        let out = String::from_utf8_lossy(&out).into_owned();
        if status.success() {
            Ok(Some(out))
        } else {
            Err(format!("adb: {out}{}", String::from_utf8_lossy(&err)).trim().into())
        }
    }
}

/// One line per requirement: what we looked for, and what to do if it is missing.
pub fn checkup() -> Vec<(&'static str, Res<String>)> {
    let sdk = find_sdk();
    let image = sdk.clone().and_then(|s| find_image(&s)).map(|(_, api)| api);
    let accel = sdk.clone().and_then(|s| acceleration(&s));
    vec![("Android SDK", sdk.map(|p| p.display().to_string())), ("Play Store image", image), ("Acceleration", accel)]
}

fn acceleration(sdk: &Path) -> Res<String> {
    let out = platform::quiet(&tool(sdk, "emulator/emulator"))
        .arg("-accel-check")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("could not run the emulator: {e}"))?;
    if out.status.success() {
        Ok("hardware virtualisation is on".into())
    } else {
        Err(platform::ACCELERATION_FIX.into())
    }
}

fn has_package(listing: &str, pkg: &str) -> bool {
    listing.lines().any(|l| l.trim().strip_prefix("package:") == Some(pkg))
}

pub fn user_home() -> Res<PathBuf> {
    env::home_dir().ok_or_else(|| "this account has no home folder".into())
}

fn tool(sdk: &Path, name: &str) -> PathBuf {
    sdk.join(format!("{name}{EXE}"))
}

fn find_sdk() -> Res<PathBuf> {
    ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .chain(platform::sdk_folders(&user_home()?))
        .find(|sdk| tool(sdk, "emulator/emulator").is_file() && tool(sdk, "platform-tools/adb").is_file())
        .ok_or_else(|| "not found. Install Android Studio, or: sdkmanager emulator platform-tools".into())
}

/// Newest installed Play Store image, as (path relative to the SDK, api name).
fn find_image(sdk: &Path) -> Res<(String, String)> {
    let abi = ABI.0;
    let image = |api: &str| Path::new("system-images").join(api).join(IMAGE_KIND).join(abi);
    fs::read_dir(sdk.join("system-images"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|api| sdk.join(image(api)).join("system.img").is_file())
        .max_by_key(|api| api_level(api))
        .map(|api| (image(&api).display().to_string(), api))
        .ok_or_else(|| format!("not found. Run: sdkmanager \"system-images;android-35;{IMAGE_KIND};{abi}\""))
}

fn api_level(name: &str) -> u32 {
    let digits = name.trim_start_matches("android-");
    digits.split(|c: char| !c.is_ascii_digit()).next().and_then(|d| d.parse().ok()).unwrap_or(0)
}

fn tail(path: &Path) -> String {
    let text = fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(8)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_match_is_exact() {
        let listing = "package:com.instagram.android.lite\r\npackage:com.a.b\r\n";
        assert!(!has_package(listing, "com.instagram.android"));
        assert!(has_package(listing, "com.a.b"));
    }

    #[test]
    fn newest_api_wins_numerically() {
        assert!(api_level("android-35") > api_level("android-9"));
        assert_eq!(api_level("android-36.1"), 36);
        assert_eq!(api_level("android-Preview"), 0);
    }
}
