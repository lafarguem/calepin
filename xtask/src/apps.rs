use anyhow::Result;

use crate::shell::run;

const BUNDLE: &str = "target/Calepin.app/Contents";

pub fn build_mac() -> Result<()> {
    run(
        ".",
        "MACOSX_DEPLOYMENT_TARGET=$(plutil -extract LSMinimumSystemVersion raw mac/Info.plist) \
         cargo build --release --locked -p calepin-core",
    )?;
    generate_bindings("swift", "mac/Sources/CalepinCore")?;
    run(
        "mac/Sources",
        "mkdir -p CalepinCoreFFI
         mv CalepinCore/CalepinCoreFFI.h CalepinCoreFFI/
         mv CalepinCore/CalepinCoreFFI.modulemap CalepinCoreFFI/module.modulemap",
    )?;
    run(
        "mac",
        "swift format lint --strict --recursive Package.swift Sources/Calepin",
    )?;
    run("mac", "swift build -c release")?;
    run(
        ".",
        &format!(
            "mkdir -p {BUNDLE}/MacOS {BUNDLE}/Resources
             cp fonts/*.ttf mac/AppIcon.icns {BUNDLE}/Resources/
             cp mac/Info.plist {BUNDLE}/
             cp mac/.build/release/Calepin {BUNDLE}/MacOS/
             codesign --force --sign - target/Calepin.app"
        ),
    )
}

pub fn build_android() -> Result<()> {
    generate_bindings("kotlin", "android/app/build/generated/uniffi")?;
    run(
        ".",
        "cargo ndk -t arm64-v8a --platform 29 -o android/app/build/generated/jniLibs \
         build --release --locked -p calepin-core",
    )?;
    run("android", "./gradlew assembleRelease")
}

fn generate_bindings(language: &str, directory: &str) -> Result<()> {
    run(".", "cargo build --locked -p calepin-core")?;
    let library = format!(
        "target/debug/{}calepin_core{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    run(
        ".",
        &format!(
            "cargo run --quiet --locked -p bindgen -- \
             generate {library} --language {language} --no-format --out-dir {directory}"
        ),
    )
}
