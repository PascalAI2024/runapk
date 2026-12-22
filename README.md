![RunAPK: Android apps on your computer, opened from their own icon](docs/img/hero.svg)

RunAPK opens Android apps on Windows, Linux and Mac. Click an icon, and the app appears in a phone-sized window. It uses Google's own Android Emulator and the real Play Store, so apps install and update the normal way.

## Start

1. [Install the Android SDK parts](docs/setup.md) (about 10 minutes, once).
2. [Download RunAPK](https://github.com/PascalAI2024/runapk/releases/latest), or build it with `cargo install --git https://github.com/PascalAI2024/runapk`.
3. Check, then open something:

```
runapk doctor
runapk open instagram
```

The first time, the app's Play Store page opens. Sign in, press Install, and then give the app its own icon:

```
runapk pin instagram Instagram
```

## How fast

![Seconds until Android is ready](docs/img/boot.svg)

`runapk stop` saves the phone exactly as it was, which is why waking it is quick. The first start is slow because Android sets itself up. Every run is in [bench.csv](docs/bench.csv); measure your own computer with `tools/bench.sh`.

## How it works

![Your icon starts runapk, which starts the emulator and uses adb to open apps](docs/img/parts.svg)

RunAPK is a small Rust program with no dependencies. It has no background service, account or tracking. [More on the inside](docs/how-it-works.md).

## Commands

| Command | What it does |
|---|---|
| `runapk open <app>` | Wakes the phone and opens the app, or its Play Store page |
| `runapk pin <app> [name]` | Makes an icon for the app |
| `runapk install <file.apk>` | Installs an APK file; list every part of a split APK |
| `runapk apps` | Lists the apps you installed |
| `runapk start` | Wakes the phone; add `--cold` for a full restart |
| `runapk stop` | Saves the phone's state and closes it |
| `runapk status` | Says `running` or `stopped` |
| `runapk doctor` | Checks your setup and says how to fix what's missing |

`<app>` is the app's package name: the part after `id=` in its Play Store web address. `instagram` works as a short name.

## Settings

Edit `.runapk/settings.ini` in your home folder, then run `runapk stop` and `runapk start`.

| Setting | Default | Change it when |
|---|---|---|
| `ram_mb` | 3072 | Heavy apps reload or close: try 4096 |
| `cores` | 4 | Your computer has cores to spare |
| `width`, `height`, `density` | 1080, 2340, 420 | You want a tablet or a smaller phone |
| `storage_gb` | 8 | You need more room; set it before the first start |
| `gpu` | host | The window is black: try `swiftshader` |
| `camera` | none | An app needs a camera: `webcam0` |
| `microphone` | no | An app needs to hear you: `yes` |

## Where it runs

| System | Tested on a real phone run |
|---|---|
| Windows 10 and 11, Intel or AMD | Yes, Windows 11 |
| Mac with an Apple chip | Yes, Mac mini M4 on macOS 27 |
| Linux, Intel or AMD | Yes, Ubuntu, on every push |
| Mac with an Intel chip | Not yet |

A real run means `tools/smoke.sh` passed: start, open apps, make an icon, stop, and wake again.

## Good to know

- Some apps refuse to run on an emulator. Banking apps and games with anti-cheat are the usual ones.
- The phone's storage lives in `.runapk`. Delete that folder and you have a brand-new phone.
- Something off? See [Troubleshooting](docs/troubleshooting.md).

[MIT licence](LICENSE). RunAPK is not made or endorsed by Google or Instagram. Android and Google Play are trademarks of Google LLC.
