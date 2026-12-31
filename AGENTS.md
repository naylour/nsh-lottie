# nsh-lottie — agent context

Independent Rust-first Lottie playback library for Native Shell (NSH), not an Enso module.

Read only the relevant document before changing code:
- [docs/SPEC.md](docs/SPEC.md): product scope, public contract, compatibility and acceptance criteria.
- [docs/BACKENDS.md](docs/BACKENDS.md): renderer selection, NSH integration and platform boundaries.
- [docs/ROADMAP.md](docs/ROADMAP.md): milestones, tests, release gates and migration.
- [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md): branch, commit and review rules.
- [docs/RELEASING.md](docs/RELEASING.md): release workflow and version synchronization.

Rules: treat existing Enso integration as a regression fixture, not a dependency. NSH 0.12 is the initial target. Preserve working behavior; verify API signatures against resolved dependency sources. No fabricated platform support, no global dependency upgrades, no hidden fallback, no renderer implementation from scratch without a documented decision. Prefer small idiomatic Rust changes and tests. Explain tradeoffs and let the maintainer implement/review key decisions; do not commit, push or publish unless explicitly requested.

Quality gates: use `mise run ci` before proposing a change; format with `mise run fmt`. Rust edition 2024, 4 spaces, 100 columns. Versions inherit `[workspace.package]`; use Conventional Commits; keep Cargo.lock synchronized. Never claim renderer support based only on host compilation.

Git workflow: one task per branch (e.g. `feat/android-backend`, `feat/portable-renderer`), no direct edits to main after the initial commit. Follow Conventional Commits and require maintainer review before merge. See docs/CONTRIBUTING.md.
