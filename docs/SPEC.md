# nsh-lottie — specification

Status: proposed contract, not implementation claims. Initial target: Native Shell 0.12, Rust edition 2024. Package: `nsh-lottie`; crate: `nsh_lottie`.

## Purpose

Play standard Lottie / Bodymovin animations inside NSH UI without requiring applications to implement parsers, timeline logic, platform bridges or renderer selection. Expose one idiomatic Rust API; use established renderer libraries behind interchangeable adapters. Independent repository and releases; Enso is a consumer, never a dependency. TSX nshm bindings are a planned second interface, not a separate renderer.

## Scope and compatibility

- MUST accept unmodified standard Lottie JSON supported by the selected reference renderer; do not invent a JSON dialect or silently strip fields.
- Android reference: Airbnb Lottie Android 6.7.1 (current Enso bridge uses it); pin exact dependencies and update deliberately. Apple reference: Airbnb lottie-ios. Desktop reference to be selected via prototype; see BACKENDS.
- “Compatible” means input format + documented playback semantics + visual parity with the pinned renderer, NOT Java/Swift API binary compatibility or guaranteed identical pixels between engines. Source-level compatibility with Enso's current Rust calls is required during migration.
- Keep a versioned feature matrix per backend: supported / partial / unsupported / untested, with fixture/test evidence. Do not claim universal coverage until verified. Upstream renderer limitations are documented, not hidden.
- Full target scope includes shapes, paths, strokes/fills/gradients, transforms, keyframes/easing, masks/mattes, precompositions, time remap/stretch, repeaters, trim paths, text/fonts, images, markers, and supported effects. Compare against upstream feature tables; 3D, expressions and advanced effects are feature-dependent, never implied by “Lottie compatible.”
- Standard JSON is the primary format. ZIP with JSON/images and .lottie (dotLottie container, distinct spec) are explicit later capabilities, tested separately. Do not treat either archive as raw JSON.

## Public API requirements

API names below are proposed Rust surface, except existing `lottie(json)`, `speed`, `looping`, `on_complete`, `on_error`, `view`, `view_at` and Android `register` which already exist in Enso. Preserve these or provide a documented migration with a compatibility adapter. Validate against NSH 0.12 source before fixing signatures.

| ID | Contract | Stage |
|---|---|---|
| A01 | `lottie(&str)` accepts JSON text; builder returns stylable NSH native element. Default autoplay once, speed 1, FitCenter; no implicit network or filesystem access. | M1 |
| A02 | Typed source: inline JSON/bytes, bundled asset, local file, user-provided async loader. Source replacement cancels prior work; stale events cannot reach new composition. Explicit URL loading optional and policy-controlled. | M2 |
| A03 | Playback controller: play, pause, resume, stop, restart, cancel, seek normalized progress, seek frame/time; query playback state and current position. Define exact semantics; do not restart on unrelated style/reactive updates. | M2 |
| A04 | Playback options: autoplay, positive speed, explicit direction/reverse, finite repetitions (0 repeats = one play), infinite loop, restart/ping-pong mode. Preserve legacy positive speed fallback behavior; new fallible setter can reject invalid numbers. | M2 |
| A05 | Bounded segment playback by frame/progress/time and marker name; deterministic inclusive/exclusive boundary conventions documented and matched to renderer. | M2 |
| A06 | `view_at(&impl Animated)` consumes NSH native animation value; no autoplay or competing clock. Clamp finite 0..1, define NaN/Inf policy; apply latest value after async load; native UI-thread updates without rebuilding component. | M1 |
| A07 | Lifecycle events: loaded/ready, started, paused/resumed, repeat, completion, cancellation, error; optional progress/frame events rate-limited. Advance/end callbacks exactly once per applicable occurrence; cancellation/unmount is not completion. | M2 |
| A08 | Typed recoverable errors (invalid composition, unsupported backend/feature, resource missing, I/O, network, oversize, invalid parameter, native bridge failure). No panic/blank silent success for malformed input. | M1/M2 |
| A09 | Intrinsic metadata: duration, frame rate/start/end, bounds, marker names/ranges, assets, diagnostics; metadata access without starting playback; shared immutable parsed composition if backend permits. | M2 |
| A10 | Layout: explicit dimensions/aspect ratio/scale mode (contain, cover, stretch, center), clipping, transparency, opacity, transforms and background through NSH; preserve density/HiDPI and resize behavior. | M2 |
| A11 | Dynamic overrides by stable keypath (color, opacity, stroke, image/text/font and supported properties), renderer mode/performance hints; no false success when capability absent. | M3 |
| A12 | Configurable bounded cache with deterministic key from source identity/content, variant and renderer/version. Deduplicate concurrent loads; eviction and cleanup; optional user-provided cache. | M3 |
| A13 | Public `Backend` selector and capability query. Auto picks documented available backend; explicit unavailable backend yields error. Fallback only if explicitly configured and feature requirements remain satisfied. | M1 |
| A14 | Accessibility: optional label/decorative role, honor reduced motion by default; configurable static-frame policy; app may explicitly override. Background/visibility and mount/unmount policy documented. | M2 |
| A15 | TSX parity via NSH module registration/type generation (source/options, events, controller and NSH animation binding where supported); same semantics as Rust with optional feature gating. | M4 |

## State/lifecycle contract

Composition states: idle → loading → ready → playing ↔ paused → completed; cancellation, failure, unmount and source replacement have explicit transitions. Controlled mode is a separate playback strategy: seek is driven externally, `play` does not silently compete. On replacement increment request generation, detach tasks/listeners, reject stale callbacks. UI operations occur on platform UI thread; parse/download/cache outside it when safe. Keep renderer objects and native lifetimes scoped to mounted view and release on drop; no unbounded callbacks or retained Activity/View. Multiple independent players may share immutable composition, never mutable progress or playback state.

## Security / resource boundaries

No telemetry, hidden network requests, permissions, executable or arbitrary host scripting. Treat JSON, images, archives and network sources as untrusted. Set documented configurable byte/pixel/depth/count/decoded size limits, timeout and cancellation; reject unsafe archive paths, links, decompression bombs and external asset escapes. External resources resolve via explicit app-owned resolver; no implicit file/HTTP access or expression execution. Redact URLs/paths and animation contents from logs by default. Preserve error categories through FFI; never unwind Rust panic across native ABI.

## Acceptance

- M1: real standalone demo validates legacy Enso calls and controlled animation on Android; valid JSON matches pinned Airbnb render at representative frames; invalid JSON and unavailable backend fail explicitly; no change to Enso until migration agreed.
- M2+: every declared API has unit/state tests and real backend integration tests. Compare reference screenshots at fixed frames on same device/settings; define tolerances based on antialiasing and font differences rather than pretending cross-engine pixel identity.
- Public README advertises only verified platforms/features and installation; no mandatory global NSH/runtime fork; crate install builds without Enso.
- See ROADMAP.md for per-stage release gates.

## References

- NSH: [native components](https://nsh.dev/docs/native-components/), [nshm](https://nsh.dev/docs/nshm/), [packaging](https://nsh.dev/docs/packaging/), [Rust](https://nsh.dev/docs/rust/).
- Airbnb: [Lottie Android source v6.7.1](https://github.com/airbnb/lottie-android/tree/v6.7.1), [Android usage](https://github.com/airbnb/lottie/blob/master/android.md), [renderer feature comparison](https://github.com/airbnb/lottie/blob/master/supported-features.md).
- [Lottie format specification](https://lottie.github.io/lottie-spec/); [dotLottie specification](https://dotlottie.io/spec/).
