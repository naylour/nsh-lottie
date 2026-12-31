# nsh-lottie

A Rust library in development for playing Lottie and Bodymovin animations in
[Native Shell (NSH)](https://nsh.dev/). Applications will use one Rust API while
the backend handles playback with a renderer suited to the target.

**Status: workspace scaffold.** No backend renders yet, and no crate is
published. The initial target is NSH 0.12 on Android. The Android prototype
still lives in Enso and is not part of this workspace.

## Workspace

| Path | Responsibility |
| --- | --- |
| `src/` | Public crate: NSH-facing API, common playback state and backend selection |
| `crates/nsh-lottie-android/` | Android registration and bridge to Airbnb Lottie Android |
| `crates/nsh-lottie-apple/` | Shared Apple adapter; iOS and macOS integration with Airbnb Lottie iOS |
| `crates/nsh-lottie-portable/` | Shared renderer adapter for desktop and other supported targets |
| `docs/` | API contract, backend design and milestones |

The root exposes three optional Cargo features: `android`, `apple` and
`portable`. Native dependencies are selected only on their matching targets;
there are no default backend features. These flags currently build the
boundaries, not the engines. Linux and Windows share the portable adapter
unless their NSH integration requires separate crates later.

## Development

Use the repository's pinned toolchain (Rust 2024 edition, declared MSRV
1.97). Use [mise](https://mise.jdx.dev/) for shared development tasks.

```sh
mise trust
mise install
mise run check
mise run ci
```

Without mise, Rustup picks up `rust-toolchain.toml` automatically:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
```

Style: four spaces, no hard tabs, 100-column rustfmt target, no manual
formatting overrides without a concrete reason. The checked-in Cargo lockfile
keeps workspace checks reproducible; downstream applications resolve their
own dependencies.

## Releases

Use Conventional Commits for Release Please to propose a changelog and
version bump. All workspace packages inherit the same version from
`[workspace.package]`. All are marked `publish = false`; release preparation
does not publish crates. To ship backends as separate registry crates, first
resolve licensing, replace path-only dependencies with versioned ones, and
test installation from a clean consumer. See [release gates](docs/ROADMAP.md)
and [release workflow](docs/RELEASING.md).

- [Specification](docs/SPEC.md)
- [Backend architecture](docs/BACKENDS.md)
- [Roadmap](docs/ROADMAP.md)
- [Contribution workflow](docs/CONTRIBUTING.md)

## License

Original nsh-lottie code is licensed under [MIT](LICENSE). Third-party libraries and redistributed artifacts retain their own licenses and notices. No external renderer is bundled in this scaffold.
