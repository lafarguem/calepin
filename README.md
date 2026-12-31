# Calepin

A small notebook for macOS and Android: type, sketch, and link whiteboards.

Current state: named notes and whiteboards, saved on the device. Notes are Markdown, styled as you type.

| | Android | Mac |
|---|---|---|
| Draw or erase | one finger | click and drag |
| Pan and zoom | two fingers | scroll, pinch |
| Undo | two-finger tap | ⌘Z |

## Build

Needs [rustup](https://rustup.rs) and Node. The Mac app also needs Xcode. The Android app also needs JDK 17, the Android SDK and NDK (`ANDROID_HOME` set), and `cargo install cargo-ndk`.

```sh
cargo xtask setup
cargo xtask mac && open target/Calepin.app
cargo xtask android && adb install -r android/app/build/outputs/apk/release/app-release.apk
```

Working rules are in [AGENTS.md](AGENTS.md).
