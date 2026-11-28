# GPU Optimizer Rust

## Build release APK

Install JDK 17, the Android SDK (platform 35 and build-tools 35.0.0), Rust stable,
the `aarch64-linux-android` Rust target, and `cargo-ndk`. Then run:

```sh
cd core-rust
cargo ndk -t arm64-v8a -o ../app/src/main/jniLibs build --release
cd ..
./gradlew assembleRelease
```

The APK is written to `app/build/outputs/apk/release/`. Pushing a version tag
such as `v1.0.0` runs the GitHub Actions workflow and publishes the APK as a
GitHub Release asset. Release signing is not configured, so the generated APK
is unsigned.