//! Settings file and the Android virtual device (AVD) files it produces.
use crate::platform::ABI;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{MAIN_SEPARATOR, Path},
};

pub type Map = BTreeMap<String, String>;

/// Every tunable, with its default. Written to `settings.ini` on first run.
const DEFAULTS: &[(&str, &str)] = &[
    ("ram_mb", "3072"),
    ("cores", "4"),
    ("width", "1080"),
    ("height", "2340"),
    ("density", "420"),
    ("storage_gb", "8"),
    ("gpu", "host"),
    ("camera", "none"),
    ("microphone", "no"),
    ("console_port", "5580"),
    ("boot_timeout_s", "240"),
];

pub fn parse(text: &str) -> Map {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

pub fn render(map: &Map) -> String {
    map.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

pub struct Settings(Map);

impl Settings {
    pub fn load(path: &Path) -> io::Result<Self> {
        let mut map: Map = DEFAULTS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        match fs::read_to_string(path) {
            Ok(text) => map.extend(parse(&text)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => fs::write(path, render(&map))?,
            Err(e) => return Err(e),
        }
        Ok(Self(map))
    }

    pub fn get(&self, key: &str) -> &str {
        &self.0[key]
    }

    pub fn number(&self, key: &str) -> Result<u32, String> {
        let v = self.get(key);
        v.parse().map_err(|_| format!("settings.ini: {key} must be a number, got '{v}'"))
    }

    /// The hardware keys we own in the AVD's config.ini.
    pub fn hardware(&self) -> Map {
        let s = |k: &str| self.get(k).to_string();
        [
            ("hw.ramSize", s("ram_mb")),
            ("hw.cpu.ncore", s("cores")),
            ("hw.lcd.width", s("width")),
            ("hw.lcd.height", s("height")),
            ("hw.lcd.density", s("density")),
            ("hw.gpu.enabled", "yes".into()),
            ("hw.gpu.mode", s("gpu")),
            ("hw.keyboard", "yes".into()),
            ("hw.camera.front", s("camera")),
            ("hw.camera.back", "none".into()),
            ("hw.audioInput", s("microphone")),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
    }
}

/// Create the device on first use, then keep its hardware in step with the settings.
/// The file is only rewritten on a real change, because a change costs a cold boot.
pub fn sync_avd(avd_home: &Path, name: &str, image: &str, api: &str, s: &Settings) -> io::Result<()> {
    let dir = avd_home.join(format!("{name}.avd"));
    fs::create_dir_all(&dir)?;
    let file = dir.join("config.ini");
    let current = match fs::read_to_string(&file) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Map::new(),
        Err(e) => return Err(e),
    };
    let mut next = if current.is_empty() { base_device(image, api, s.get("storage_gb")) } else { current.clone() };
    next.extend(s.hardware());
    if next != current {
        fs::write(&file, render(&next))?;
    }
    fs::write(
        avd_home.join(format!("{name}.ini")),
        format!("avd.ini.encoding=UTF-8\npath={}\ntarget={api}\n", dir.display()),
    )
}

fn base_device(image: &str, api: &str, storage_gb: &str) -> Map {
    let (abi, cpu) = ABI;
    parse(&format!(
        "PlayStore.enabled=yes\nabi.type={abi}\nhw.cpu.arch={cpu}\nimage.sysdir.1={image}{MAIN_SEPARATOR}\n\
         tag.id=google_apis_playstore\ntag.display=Google Play\ntarget={api}\n\
         disk.dataPartition.size={storage_gb}G\nhw.sdCard=no\nhw.gps=no\nhw.mainKeys=no\n\
         hw.initialOrientation=portrait\nshowDeviceFrame=no\nvm.heapSize=384M\n\
         fastboot.forceFastBoot=yes\nfastboot.forceColdBoot=no\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("runapk-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn user_settings_override_defaults_and_reach_the_device() {
        let d = temp("override");
        fs::write(d.join("settings.ini"), "# mine\nram_mb = 4096\n").unwrap();
        let s = Settings::load(&d.join("settings.ini")).unwrap();
        sync_avd(&d, "t", "img", "android-35", &s).unwrap();
        let cfg = parse(&fs::read_to_string(d.join("t.avd/config.ini")).unwrap());
        assert_eq!(cfg["hw.ramSize"], "4096");
        assert_eq!(cfg["hw.cpu.ncore"], "4");
        assert_eq!(cfg["image.sysdir.1"], format!("img{MAIN_SEPARATOR}"));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn sync_keeps_keys_the_emulator_added() {
        let d = temp("keep");
        let s = Settings::load(&d.join("settings.ini")).unwrap();
        sync_avd(&d, "t", "img", "android-35", &s).unwrap();
        let file = d.join("t.avd/config.ini");
        let mut text = fs::read_to_string(&file).unwrap();
        text.push_str("avd.id=added\n");
        fs::write(&file, text).unwrap();
        sync_avd(&d, "t", "other", "android-36", &s).unwrap();
        let cfg = parse(&fs::read_to_string(&file).unwrap());
        assert_eq!(cfg["avd.id"], "added");
        assert_eq!(cfg["image.sysdir.1"], format!("img{MAIN_SEPARATOR}"), "an existing device keeps its image");
        fs::remove_dir_all(d).unwrap();
    }
}
