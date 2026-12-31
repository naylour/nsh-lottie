# Android build and verification

This document records how the Android adapter (`nsh-lottie-android`) is built,
rebuilt, packaged, and verified against Airbnb Lottie Android 6.7.1 and NSH 0.12.

## Bundled DEX & reproducible rebuild

- Upstream pinned version: `com.airbnb.android:lottie:6.7.1`
- Minimum Android API: `26`
- Repackaging rule: `-repackageclasses 'com.naylour.nsh.lottie.internal'` in
  `crates/nsh-lottie-android/android/rules.pro` (avoids duplicate-class clashes
  with host apps that already depend on Airbnb Lottie or AndroidX).
- Third-party license notice:
  `crates/nsh-lottie-android/android/LICENSE-DEPENDENCIES.txt` (Apache 2.0).

To rebuild `crates/nsh-lottie-android/android/lottie.dex`:

```sh
cd crates/nsh-lottie-android/android
./rebuild.sh
```

Requirements:
- Android SDK (`ANDROID_HOME` or `ANDROID_SDK_ROOT`) with `platforms/android-36/android.jar`
  and `build-tools/36.0.0/lib/d8.jar` (includes R8).
- JDK (`javac` supporting `--release 11`, and `java`).
- Network access to Maven Central / Google Maven (or pre-populated `LOTTIE_CACHE`).

Pinned SHA-256 checksums are verified inside `rebuild.sh`.

## Packaging from a standalone consumer

`crates/nsh-lottie-android/Cargo.toml` declares:

```toml
[package.metadata.nsh.android]
libraries = ["android/lottie.dex"]
```

From `examples/android-demo`:

```sh
nsh package --target android --abi arm64-v8a
```

For size-optimized release builds (applies to NSH's internal `runner` profile):

```sh
CARGO_PROFILE_RUNNER_OPT_LEVEL=z \
CARGO_PROFILE_RUNNER_LTO=fat \
CARGO_PROFILE_RUNNER_CODEGEN_UNITS=1 \
CARGO_PROFILE_RUNNER_STRIP=symbols \
CARGO_PROFILE_RUNNER_DEBUG=0 \
CARGO_PROFILE_RUNNER_INCREMENTAL=false \
nsh package --target android --abi arm64-v8a
```

Or run on a connected device/emulator:

```sh
nsh run --target android
```

## Measured APK footprint (`examples/android-demo`, `arm64-v8a`)

| Artifact | Default `runner` profile | Size-optimized `CARGO_PROFILE_RUNNER_*` |
| --- | ---: | ---: |
| `lib/arm64-v8a/libnsh.so` (raw) | 8.92 MiB | 5.66 MiB |
| `lib/arm64-v8a/libnsh.so` (compressed) | 4.36 MiB | 3.06 MiB |
| `classes.dex` (NSH Java host) | 492 KiB | 492 KiB |
| `classes2.dex` (`lottie.dex`, 214,668 B raw) | 113.7 KiB | 113.7 KiB |
| **Total APK** | **4.8 MiB** | **3.6 MiB** |

## Verification checklist (device / CI)

- [x] `rebuild.sh` succeeded with updated `LottiePlayer.java` and `rules.pro` (all 5 SHA-256 verified).
- [x] `lottie.dex` size recorded after R8 shrinking: `214,668` bytes raw (`113.7 KiB` compressed in APK).
- [x] `cargo check --workspace --target aarch64-linux-android --features android` succeeded.
- [x] `cargo clippy --workspace --target aarch64-linux-android --features android -- -D warnings` succeeded.
- [x] `examples/android-demo` packaged cleanly for `arm64-v8a` with `classes2.dex` auto-bundled from Cargo metadata.
- [x] Installed and launched on real hardware (**TECNO LI7, Android 15 / API 35, `arm64-v8a`**): zero logcat errors/crashes; `dumpsys activity top` confirmed `com.naylour.nsh.lottie.LottiePlayer` mounted & visible at `484×484 px` (`176 dp × 2.75`).
- [ ] Verify on Android API 26 (minimum supported API) emulator/device.
- [ ] Verify legacy calls: `lottie(json).speed(...).looping(...).on_complete(...).on_error(...).view()`.
- [ ] Verify `view_at(&progress)` external animation binding without competing clock.
- [ ] Verify `LottieController`: `play`, `pause`, `resume`, `stop`, `restart`, `cancel`,
      `seek_progress`, `seek_frame`, `seek_to_marker`, `set_speed`, `reverse_speed`,
      `set_repeat_count`, `set_repeat_mode`, `set_segment`, `clear_segment`,
      `set_render_mode`, `set_color_override`, `clear_overrides`.
- [ ] Verify `on_ready` metadata and NSH intrinsic size update (`context.set_size`).
- [ ] Verify invalid JSON, oversize JSON, unsafe asset path, and missing asset emit typed errors.
- [ ] Verify detach pauses playback without firing `on_complete`.
- [ ] Verify cancel emits `on_cancel`, not `on_complete`.
- [ ] Verify two simultaneous players with identical JSON share cached composition without shared mutable state.
- [ ] Compare rendered frames at start/middle/end against raw Airbnb Lottie Android sample app.

## Host-verified vs target-pending

Host-only checks (`cargo fmt`, `cargo clippy`, `cargo test`, `cargo doc`, `cargo package --list`)
do **not** substitute for real Android compilation or device rendering verification.
Always record which checks actually ran on the current machine.
