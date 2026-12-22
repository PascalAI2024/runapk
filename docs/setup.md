# Setup

RunAPK needs three free parts from Google: the **emulator**, **platform-tools** and a **Play Store phone image**. Allow about 10 GB of disk space and 8 GB of memory or more.

## The easy way: Android Studio

1. Install [Android Studio](https://developer.android.com/studio) and open it once, so it can download the SDK.
2. Open **More Actions > SDK Manager**.
3. Under **SDK Tools**, tick *Android Emulator* and *Android SDK Platform-Tools*.
4. Under **SDK Platforms**, tick *Show Package Details*, then under Android 15 tick the *Google Play* image for your processor:

| Your computer | Image |
|---|---|
| Windows, Linux, Intel Mac | Google Play Intel x86_64 Atom System Image |
| Mac with an Apple chip | Google Play ARM 64 v8a System Image |

You can close Android Studio for good after this.

## The terminal way

With Google's [command-line tools](https://developer.android.com/studio#command-line-tools-only):

```
sdkmanager emulator platform-tools "system-images;android-35;google_apis_playstore;x86_64"
```

On an Apple chip, end it with `arm64-v8a` instead of `x86_64`.

## Turn on acceleration

Without this, Android is too slow to use.

| System | What to do |
|---|---|
| Windows | *Turn Windows features on or off* > tick **Windows Hypervisor Platform** > restart |
| Linux | `sudo usermod -aG kvm $USER`, then log in again |
| Mac | Nothing, it's built in |

## Check

```
runapk doctor
```

```
ok    Android SDK: C:\Android\sdk
ok    Play Store image: android-35
ok    Acceleration: hardware virtualisation is on
```

Any line that starts with `FIX` says what to do. If your SDK is in an unusual folder, set `ANDROID_HOME` to it.
