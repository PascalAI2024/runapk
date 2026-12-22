# Troubleshooting

Start with `runapk doctor`. The emulator's own messages are in `.runapk/emulator.log`.

| What you see | What to do |
|---|---|
| `FIX   Acceleration` | [Turn on acceleration](setup.md#turn-on-acceleration) |
| `Android did not finish starting in time` | Run `runapk start` again. On a slow computer, raise `boot_timeout_s` in the settings |
| The window is black or flickers | Update your graphics driver, or set `gpu = swiftshader` (slower, works anywhere) |
| `the phone is not responding, restarting it` | Nothing. The saved state was stuck, so RunAPK is doing a full start. Your apps and sign-ins stay |
| An app is stuck, or the phone acts strangely | `runapk stop`, then `runapk start --cold`. Your apps and sign-ins stay |
| An app says the device isn't supported | It blocks emulators. RunAPK doesn't try to get around that |
| Typing does nothing | Click inside the phone window first |
| `console_port` is in use | Pick another even number from 5554 to 5682 |
| You want a brand-new phone | `runapk stop`, then delete `.runapk/avd`. This erases its apps and sign-ins |

Still stuck? [Open an issue](https://github.com/PascalAI2024/runapk/issues) with the output of `runapk doctor` and the last lines of `emulator.log`.
