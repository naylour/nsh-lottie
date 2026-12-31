# Architecture and platform backends

## Decision

One public crate and one API; backend-specific renderer implementations behind a shared internal contract. Prefer native engines where mature. A cross-platform Rust backend is an optional additional choice, not a prerequisite for Android. Do not run Android's Java/JNI renderer on Apple or desktop.

| Target | Auto candidate | Status at specification |
|---|---|---|
| Android (API 26+, NSH 0.12) | Airbnb lottie-android 6.7.1 via Java bridge + JNI | Implemented & verified standalone on Android 15 (arm64-v8a, R8 DEX 214.7 KiB) |
| iOS / macOS | Airbnb lottie-ios (Swift, UIKit/AppKit/Core Animation) via small stable FFI bridge | Planned; verify SDK/packing/linking on Mac |
| Linux / Windows | Portable Rust renderer, e.g. Velato with suitable rendering sink | Planned; evaluate actual feature coverage and host surface |
| Android / Apple too | Optional same portable backend | Planned, explicit selection after integration tests |
| Web | Browser integration with lottie-web or verified wasm renderer | Planned; verify NSH web host's extension and canvas/DOM integration |
| GPUI | Portable renderer integrated with GPUI/NSH surface | Planned |
| TUI | Unsupported initially; explicit error or documented static preview | Not advertised |

## Renderer selection

Proposed public selector `Auto | AndroidNative | AppleNative | Portable | Web` (exact shape subject to API review). Config and feature sets must keep unused dependencies out of builds. Auto prefers established native renderer if compiled for that target; otherwise portable when compiled and supported. No implicit switch after a render/load error. App can opt into fallback order; capability query exposes actual implementation/version and known limits. If no backend compiled, host/headless builds must still permit testing core logic and return UnsupportedBackend or documented compile-time error for render path.

Portable renderer candidates:
- [Velato](https://github.com/linebender/velato): Rust Lottie parser/timeline, Vello optional, RenderSink enables existing renderer use. Upstream explicitly lists missing advanced effects. Prototype offscreen/surface integration before picking; measure GPU, dependencies, memory, shapes/images/text support.
- [ThorVG](https://github.com/thorvg/thorvg): mature C++ renderer with C API, alternative if portable Rust renderer lacks essential parity. Its own [feature matrix](https://github.com/thorvg/thorvg/wiki/Lottie-Support) is the baseline. Not “pure Rust”; FFI + toolchain cost is a conscious choice.
- [lottie-ios](https://github.com/airbnb/lottie-ios) has both iOS and macOS targets; [lottie-web](https://github.com/airbnb/lottie-web) is the upstream browser renderer. Pin releases, review license and transitive dependencies.

## Workspace boundaries

```text
src/                          # public API, selection, common playback state
crates/nsh-lottie-android/    # Android NSH registration, JNI bridge, Java player & DEX
crates/nsh-lottie-apple/      # shared iOS/macOS Swift bridge (scaffold)
crates/nsh-lottie-portable/   # portable renderer integration (scaffold)
examples/android-demo/        # standalone Rust NSH Android demo
tests/                        # API, validation, and performance-proof tests
docs/
```

The root package is the only public API. The three internal crates establish
build boundaries and initially contain no renderers. Root Cargo features
select optional dependencies; Android and Apple dependencies are additionally
target-gated. Keep iOS/macOS in one crate while they share the renderer, and
Linux/Windows in the portable crate unless a concrete need justifies a split.

Shared code owns source/options/state/validation and public events, not
renderer internals. Extract a shared contract crate only if adapters need
common types and depending on the root would cause a dependency cycle. The
backend contract must support composition load, metadata, playback or
submitted frame, seek, visibility/layout, capability negotiation and drop.
Avoid a global singleton holding native views; route events per instance.

## NSH integration

- NSH 0.12 dependency sources and versions must match app/CLI. Native registration names scoped to package/author, never reserved `nsh/`; preserve existing `com.naylour.nsh.lottie` for Android migration.
- Initial bridge uses `native(...)`, native props/events, animated prop on NSH thread, and explicit Android component registration. Validate `#[native_components(android)]` host registration and public APIs against resolved crate. Explore native module macros for automatic registration/TSX; prove with separate demo, no assumptions.
- Native backends return actual platform views and participate in NSH layout. Never embed a WebView solely for Android playback. Portable backend must prototype shared NSH-compatible canvas/surface, correct scaling/clipping, event routing and native composition; avoid serializing pixels/props through JS/Rust every frame. No claim that Vello automatically integrates with NSH.
- Android: use existing Java LottieDrawable bridge; retain JNI safety, typed error, UI thread ownership, asynchronous parsing, token/generation check. Inspect existing R8-minimized DEX (about 176 KiB on disk); verify full parity does not require stripped APIs/resources. Existing `[package.metadata.nsh.android]` with `libraries = ["android/lottie.dex"]` works in Enso; confirm packaging from standalone crate. Check duplicate classes in hosts already containing Lottie/AndroidX, dependencies/resources/shrinker. Compare official AAR/Maven workflow vs reproducible DEX and document chosen approach.
- Apple: Swift/ObjC-compatible narrow ABI, retain/release ownership, dispatch to main thread, AppKit/UIKit view adapter. Test static/dynamic linking, NSH package metadata and distribution requirements including simulator/device separately; no Java.
- Web: verify host/runtime constraints (no assumed DOM APIs inside QuickJS). Use supported canvas/host bridge or tested wasm only.

## Performance / reliability

Benchmark against equivalent raw reference renderer on same device/settings: first frame, cold/warm load, frame timings p50/p95/p99, allocations/CPU/RAM, APK/package incremental size and idle overhead. Establish baseline before numeric budgets. For simple animations target 60 Hz within 16.7 ms/frame and no continuous idle redraw; report actual results, not promises. Measure 120 Hz where supported; no artificial caps unless app config. Share immutable parsed data; never replay parse at every frame. Stress repeated mount/unmount, rotation/background, controlled seek at high frequency, parallel players, cancellation and renderer error. Record tools, hardware, sample, versions and release build flags.
