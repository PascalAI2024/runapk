# How it works

## Opening an app

![Opening an app wakes the phone if it is asleep, then opens the app or its Play Store page](img/open.svg)

## The phone's life

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Awake: first start, 20 to 55 s
    Awake --> Asleep: stop, about 3 s
    Asleep --> Awake: start, 4 to 6 s
    Asleep --> Awake: start --cold, 10 to 25 s
```

Asleep means the emulator is closed and its memory is saved on disk. Nothing of the phone keeps running.

If the phone wakes up frozen, RunAPK notices within about 25 seconds and restarts it. Your apps and sign-ins stay.

## The code

| File | Its job |
|---|---|
| [`main.rs`](../src/main.rs) | Reads the command, checks app and icon names |
| [`device.rs`](../src/device.rs) | Finds the SDK; starts, stops and talks to the phone |
| [`config.rs`](../src/config.rs) | Turns `settings.ini` into the emulator's device files |
| [`platform/`](../src/platform) | Icons, windows and folders for each system |
| [`tools/`](../tools) | Draws the icon and these pictures, runs the benchmark |

## The files it keeps

```
~/.runapk
├── settings.ini      your settings
├── emulator.log      what the emulator said last time
└── avd/runapk.avd    the phone: storage and saved state
```

RunAPK never touches phones you made in Android Studio.

## Choices worth knowing

| Choice | Why |
|---|---|
| Google's emulator, not our own | It is maintained, accelerated on all three systems, and has the real Play Store |
| Device files written directly | No Java needed to create the phone |
| Files rewritten only on a real change | A changed device can't use its saved state, so it would start slowly |
| App names checked before use | They end up in a command inside Android, so only real package names pass |
| "Ready" means apps answer | A phone can report that it has started while nothing in it responds |
| Port 5580 | Keeps clear of the ports Android Studio picks first |

## Working on it

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
sh tools/bench.sh 3        # stops and restarts your phone
python tools/draw.py       # redraws docs/img
```

Set `RUNAPK_HEADLESS=1` to run the phone without a window. Every push also starts a real Android phone in CI, using `tools/smoke.sh`. Run that script yourself on a new kind of computer.
