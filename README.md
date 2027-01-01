# Calepin

A small notebook for macOS and Android: type, sketch, and link whiteboards.

Current state: named notes and whiteboards, saved on the device and synced, encrypted, between the Mac and the phone. Notes are Markdown, styled as you type. Past versions of a page can be read and restored, and one page can be shared, or everything exported, as Markdown files.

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

## Sync server

`server` is a Cloudflare Worker that stores encrypted batches of changes in a D1 database, on the free plan. It never has the key. The first notebook to start syncing owns it. To run your own, change `SERVER_URL` in `core/src/sync.rs`, then:

```sh
cd server
npx wrangler d1 create calepin
npx wrangler d1 execute calepin --remote --file schema.sql
npx wrangler deploy
```

Working rules are in [AGENTS.md](AGENTS.md).
