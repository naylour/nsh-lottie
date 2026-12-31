# Implementation plan and definition of done

All boxes are tasks, not claims. Maintain small testable commits, note decisions in docs; keep source repo and Enso migration separate. The existing code is at `../enso/crates/nsh-lottie` as of 2026-12-31. It uses NSH 0.12, Rust 2024, Lottie Android 6.7.1 and R8-compiled DEX. README is stale (0.11, old packages path). Current features: embedded JSON, mount autoplay, positive speed, bool loop, completion/error, external animated progress; no URL/assets/ZIP, generalized controller, cross-platform implementations or publishing metadata. `publish = false` currently blocks crates.io. Existing code was inspected, not independently built for this spec.

## M0 — Prepare, no migration yet
- [ ] Verify package name on crates.io and repo ownership; choose license after auditing inherited code and redistribution obligations (recommend Apache-2.0 or MIT/Apache-2.0 for original work; preserve all upstream licenses/NOTICE).
- [ ] Copy reviewed source into independent repo only when authorized; inventory dependency versions, LICENSE files and DEX origin; no Enso assets, private material or paths.
- [ ] Establish `Cargo.toml`, Rust MSRV, NSH 0.12 compatibility policy, README, CHANGELOG, reproducible build instructions; keep initial crate private/unpublished until acceptance.
- [ ] Add independent minimal NSH Rust app; record current behavior using existing Enso API and licensed Lottie fixtures. Inspect upstream pinned API/feature table; baseline size and performance.
- [ ] Document public API decisions and feature/capability matrix; actual tested targets distinguished from intended ones.

## M1 — Android baseline + cross-platform boundary (first public candidate)
- [ ] Extract Android adapter, common source/state/options/errors and backend selector; platform cfg prevents Java dependencies on other targets.
- [ ] Preserve legacy builder/control calls, safe fallback values and mount/unmount semantics; explicit unsupported platform behavior; prove NSH styling/layout and UI-thread animated binding.
- [ ] Verify Android package on clean external NSH 0.12 app both run/debug and release packaging; test API 26 minimum + current API, at least arm64 and emulator x86_64 when supported.
- [ ] Rebuild DEX deterministically with pinned official artifacts and checksums, record toolchain versions; test packaging/duplicate dependencies/resources. Publish source alongside redistributed binaries and licenses/notices as required.
- [ ] Check invalid payload, missing backend, async stale load, repeated mount/drop, controlled progress, two players. Run independent consumer and compare frame snapshots to raw upstream.
- [ ] Document Android-only **implemented support** and planned backends; do not promise full Lottie format support until M2/M3 fixture validation.
- [ ] Only after checking clean packaging, choose version/tag and migrate Enso dependency in a separate reviewed change. Git revision/version or crates.io, not submodule. Regression: existing loader/home behavior and app package.

## M2 — Functional API parity
- [ ] Typed sources/resolver, local bytes/assets/files, explicit optional network, size/error policies.
- [ ] Typed controller (play/pause/resume/stop/restart/seek, reverse/direction, finite/infinite/ping-pong, segment/marker), event exactly-once/state machine.
- [ ] Metadata, fit/layout, visibility/background, reduced motion; asset/image/font support required by reference; no hidden loading of external files.
- [ ] Tests for negative/NaN/out-of-range/zero-length, high frequency progress, repeat/segment boundaries, cancellation during parsing, source changes and large/malformed data.
- [ ] Validate portable backend prototype in real NSH Linux and Windows hosts. Evaluate Velato and alternatives on same fixture corpus: rendering coverage, API complexity, SDK/ABI, size, perf, licensing. Choose via recorded decision; never call an untested backend stable.

## M3 — Backends and advanced parity
- [ ] Implement portable backend with shared controller and capabilities. Test first Linux/Windows, then optional Android/macOS/iOS if feasible; build and run each claimed target.
- [ ] Implement Apple Lottie Swift adapters on actual macOS/iOS build machines; simulator/device, AppKit/UIKit and link/package tests. Prefer native backend under Auto on Apple.
- [ ] Implement per-backend advanced feature support, keypath overrides, cache, ZIP/dotLottie where supported, explicit capability errors; test external image/font path, masks/mattes, gradients, text, frame timing, precomps, time remap, markers, repeaters/effects. Document unsupported features from pinned upstream.
- [ ] Establish cross-backend visual/semantic fixture suite. Any mismatch: fix adapter, record known upstream limitations or mark unsupported. No false parity declarations.

## M4 — TSX and opportunity targets
- [ ] NSHm binding using NSH's native module registration APIs, generated declarations and same state contracts. Test pure TSX demo on supported host and mixed Rust/TSX installation and packaging.
- [ ] Investigate Web renderer/supported host surface and GPUI; implement after prototype passes. TUI remains unsupported until meaningful design. Add platform-specific examples only after actual tests.

## Continuous quality gates
- `cargo fmt --check`, clippy (supported targets/features), `cargo test`, docs tests, feature/cfg matrix and consumer smoke tests.
- CI: Linux core; Android cross-check + real/emulated integration; Windows/macOS target checks and runtime tests when backend claimed; Apple Swift builds on Mac. Expose skipped tests and unsupported platforms.
- Fixtures: original simple JSON and licensed public samples with provenance. Golden frames at start/middle/end and markers; compare same renderer/device/DPI and tolerance. No copyrighted third-party animations without distribution rights.
- Negative cases: malformed schema, extreme values, oversized compressed/uncompressed assets, malicious archive paths, inaccessible files, network timeouts, unavailable backend, FFI/lifecycle errors. Ensure no crash, leak or unexpected permission/network.
- Benchmarks as BACKENDS.md; publish measurable package-size delta, not source DEX size as total APK impact.
- Dependency audit and redistribution inventory (SPDX, license/NOTICE, checksums); prefer reproducible builds and locked tool versions for examples. Changes to upstream versions rerun regression matrix.

## Release / Directory checklist
- [ ] English README with real support/feature matrix, minimal use, native registration, examples, compatibility policy, known limitations and backend selection.
- [ ] License/third-party notices, source code and rebuild recipe; no bundled proprietary content.
- [ ] Verify clean external clone; `cargo package --list` / `cargo publish --dry-run` when appropriate, include required platform assets, omit bulky unrelated artifacts. User approves publishing.
- [ ] Public GitHub repo, semver tag and changelog; crates.io package when validated. Directory is discovery, not dependency registry.
- [ ] Submit own PR to [longbridge/nsh-showcases](https://github.com/longbridge/nsh-showcases): fork, `directory/nsh-lottie/manifest.json` only, category library or component (choose honestly), accurate English description <= 280 weighted chars, public https source, actual tested platform array (initially Android), maintainer-confirmed publishedAt. Follow [CONTRIBUTING](https://github.com/longbridge/nsh-showcases/blob/main/CONTRIBUTING.md). Link [Directory](https://nsh.dev/directory/). Do not submit until working current NSH release and evidence are available.

Completion of each milestone means implementation + tests + documentation + known limitations reviewed by maintainer. Not all milestones are required for Android-first release; no marketing claim of full parity before capability evidence.
