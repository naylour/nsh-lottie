# nsh-lottie

Rust-first Lottie / Bodymovin playback library for [Native Shell (NSH)](https://nsh.dev/) 0.12.
Applications use one idiomatic Rust API while target-specific adapters drive established native
renderers behind strict Cargo feature and platform `cfg` boundaries.

**Status: Android backend ready for `0.1.0` release.**
Only Android (`android` feature on `target_os = "android"`) currently renders animations via the
bundled Airbnb Lottie Android 6.7.1 bridge. Standalone packaging and runtime launch were verified
on **TECNO LI7 (Android 15, API 35, `arm64-v8a`)**. Apple (`apple`) and portable (`portable`)
crates are reserved workspace boundaries and report unavailable at runtime.

## Platform support matrix

| Target | Feature | Backend | Status |
| --- | --- | --- | --- |
| Android (API 26+, NSH 0.12) | `android` | Airbnb Lottie Android 6.7.1 (R8 DEX) | Implemented (bridge + split props + controller + KeyPath overrides) |
| iOS / macOS | `apple` | Airbnb lottie-ios (planned) | Reserved scaffold — returns `UnsupportedBackend` |
| Linux / Windows | `portable` | TBD (Velato / ThorVG prototype) | Reserved scaffold — returns `UnsupportedBackend` |
| Web | — | lottie-web (planned) | Reserved — returns `UnsupportedBackend` |

Nothing Java/JNI-related is pulled into non-Android targets, and nothing Apple-related is pulled
into non-Apple targets.

## Installation & target configuration

Keep platform backends isolated with target-specific dependencies in your app's `Cargo.toml`:

```toml
[dependencies]
nsh-lottie = "0.1" # or git/path while unpublished

[target.'cfg(target_os = "android")'.dependencies]
nsh-platform-android = { version = "0.12", default-features = false }
nsh-lottie = { version = "0.1", features = ["android"] }
```

Register the Android component in your app's `#[native_components(android)]` hook:

```rust
use nsh_core::prelude::*;

#[native_components(android)]
fn android_components(components: &nsh::Components) {
    nsh_lottie::register(components);
}
```

## Quick start

### Simple playback (legacy-compatible)

```rust
nsh_lottie::lottie(include_str!("../assets/pulse.json"))
    .speed(1.5)
    .looping(true)
    .on_complete(|| println!("done"))
    .on_error(|msg| eprintln!("error: {msg}"))
    .view()
    .size(px(176.))
```

### Imperative controller, segments, rendering hints & KeyPath overrides

```rust
let controller = nsh_lottie::LottieController::new();

nsh_lottie::lottie_asset("animations/pulse.json")
    .controller(controller)
    .autoplay(false)
    .repeat_count(nsh_lottie::RepeatCount::Times(2))
    .repeat_mode(nsh_lottie::RepeatMode::Reverse)
    .scale_mode(nsh_lottie::ScaleMode::Contain)
    .render_mode(nsh_lottie::RenderMode::Hardware)
    .async_updates(nsh_lottie::AsyncUpdates::Enabled)
    .reduced_motion(nsh_lottie::ReducedMotionPolicy::RespectSystem)
    .color_override(&["**", "Fill 1"], 0xFF_FF_3B_30)
    .on_ready(|info| println!("{}ms @ {}fps", info.duration_ms, info.frame_rate))
    .on_typed_error(|err| eprintln!("{err}"))
    .view()
    .size(px(176.));

controller.play();
controller.set_segment(&nsh_lottie::Segment::Progress { min: 0.2, max: 0.8 });
controller.seek_progress(0.5);
```

### External NSH animation binding (no competing clock)

```rust
nsh_lottie::lottie(include_str!("../assets/pulse.json"))
    .view_at(&progress)
    .size(px(176.))
```

### Explicit backend selection (safe on any host)

```rust
let view = nsh_lottie::lottie(json).try_view(nsh_lottie::Backend::Auto)?;
let caps = nsh_lottie::Backend::AndroidNative.capabilities();
```

## Architecture & performance optimizations

- **Split props (`source`, `playback`, `render`)**: updating playback options, segments, or
  KeyPath overrides does **not** re-serialize or re-parse the composition JSON across JNI.
- **Deterministic content-hash cache keys**: inline JSON gets a fast FNV-1a 64-bit cache key
  by default (`CachePolicy::Auto`), enabling Airbnb's `LottieCompositionCache` and source
  deduplication on repeated renders.
- **Single reusable event sink**: one `java.util.function.BiConsumer` proxy is allocated per
  mounted view (instead of one per playback request).
- **Seek deduplication & cached `JMethodID`s**: `SeekFilter` drops non-finite and redundant
  progress seeks within `1e-5` before crossing JNI; hot methods (`seekProgress`, `play`,
  `pause`, `resume`, `stop`, `restart`, `cancel`, `seekFrame`, `setSpeed`, `release`) use
  cached `JMethodID`s.
- **Lifecycle safety**: natural completion, repeat, pause, resume, start, cancel, and error
  events are distinguished accurately; detaching pauses without emitting completion; stale
  async parses are dropped via generation counters.

## Android APK footprint

Measured on `examples/android-demo` (`nsh package --target android --abi arm64-v8a`, NSH 0.12):

- `classes2.dex` (bundled `lottie.dex` — Airbnb Lottie Android 6.7.1 + `LottiePlayer` + R8-shrunk
  Okio/AndroidX): **214.7 KiB raw / 113.7 KiB compressed in APK**.
- Rust dependencies added by `nsh-lottie`: zero heavy crates beyond `nsh-core`,
  `nsh-platform-android` (`default-features = false`), and `serde_json` (already in NSH).
- Because `nsh package` compiles `libnsh.so` under Cargo's `runner` profile, passing the
  `CARGO_PROFILE_RUNNER_*` environment variables shrinks the demo APK from **4.8 MiB → 3.6 MiB**
  (`libnsh.so`: 8.92 MiB → 5.66 MiB raw, −26% compressed APK):

```sh
CARGO_PROFILE_RUNNER_OPT_LEVEL=z \
CARGO_PROFILE_RUNNER_LTO=fat \
CARGO_PROFILE_RUNNER_CODEGEN_UNITS=1 \
CARGO_PROFILE_RUNNER_STRIP=symbols \
CARGO_PROFILE_RUNNER_DEBUG=0 \
CARGO_PROFILE_RUNNER_INCREMENTAL=false \
nsh package --target android --abi arm64-v8a
```

- For Google Play releases, use `--format aab` so the store serves per-device ABI splits, and keep
  `nsh-platform-android = { version = "0.12", default-features = false }`.

## Workspace

| Path | Responsibility |
| --- | --- |
| `src/` | Public API, backend selection, typed errors, options, controller, events |
| `crates/nsh-lottie-android/` | Android NSH registration, JNI bridge, Java player & R8 DEX |
| `crates/nsh-lottie-apple/` | Reserved iOS/macOS adapter boundary |
| `crates/nsh-lottie-portable/` | Reserved portable desktop/cross-platform adapter boundary |
| `examples/android-demo/` | Standalone NSH 0.12 Android demo app |
| `docs/` | Specification, backend design, validation guide, roadmap |

## Development

Use Rust 2024 edition (MSRV 1.97). With [mise](https://mise.jdx.dev/):

```sh
mise run fmt
mise run ci
```

Without mise:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
```

## Releases

All workspace members share `[workspace.package].version` (`0.1.0`) and have `publish = true`.
Internal workspace dependencies declare matching versions alongside their paths. Publish to
crates.io in dependency order:

```sh
cargo publish -p nsh-lottie-android
cargo publish -p nsh-lottie-apple
cargo publish -p nsh-lottie-portable
cargo publish -p nsh-lottie
```

See [release gates](docs/ROADMAP.md), [release workflow](docs/RELEASING.md), and
[Android validation](docs/ANDROID-VALIDATION.md) before publishing.

## License

Original `nsh-lottie` code is licensed under [MIT](LICENSE).
The Android DEX bundles Airbnb Lottie Android 6.7.1 and transitive Apache-2.0 dependencies;
see [LICENSE-DEPENDENCIES.txt](crates/nsh-lottie-android/android/LICENSE-DEPENDENCIES.txt).
