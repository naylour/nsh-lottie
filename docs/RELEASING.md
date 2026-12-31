# Releasing

The workspace is configured for unified publication (`publish = true`) across
all four crates. All internal workspace dependencies declare matching explicit
versions alongside their local `path` entries so `cargo publish` can resolve
them on crates.io.

## GitHub release workflow (`release-plz`)

Releases are fully automated by [release-plz](https://release-plz.dev/) via
[`.github/workflows/release.yml`](../.github/workflows/release.yml) and
[`release-plz.toml`](../release-plz.toml) using only GitHub's built-in
`GITHUB_TOKEN` (no extra GitHub PAT is required):

1. Merge releasable changes to `main` with Conventional Commit messages such as
   `feat(android): add native Lottie playback` or `fix(android): pause on detach`.
2. On every push to `main`, **Release** runs the release gates first:
   - `cargo fmt --all -- --check`
   - `cargo clippy` (all features and `--no-default-features`)
   - `cargo test --workspace --all-features --locked`
   - `cargo doc --workspace --all-features --no-deps --locked` (`RUSTDOCFLAGS=-D warnings`)
   - Workspace version alignment (`[workspace.package]` vs internal `[workspace.dependencies]`)
   - Android cross-compile Clippy (`aarch64-linux-android`) and presence of
     `lottie.dex`, `LICENSE-DEPENDENCIES.txt`, `LottiePlayer.java`, `rules.pro`,
     and `rebuild.sh`
3. After the gates pass, `release-plz release` checks crates.io:
   - If the current workspace version in `Cargo.toml` is not yet published on
     crates.io, it publishes all four crates in topological dependency order
     (`nsh-lottie-android`, `nsh-lottie-apple`, `nsh-lottie-portable`, waits
     for crates.io index visibility, then `nsh-lottie`), creates tag `vX.Y.Z`,
     and creates the GitHub Release.
   - If the current version is already published, this step is a fast no-op.
4. Next, `release-plz release-pr` inspects commits since the last release and
   opens (or updates) a Release PR bumping `[workspace.package].version`,
   internal `[workspace.dependencies]`, `Cargo.lock`, and `CHANGELOG.md`.
5. Review and merge the Release PR. That merge pushes to `main` and triggers
   step 3 automatically to publish the new version.

If GitHub refuses to open the Release PR, enable **Settings → Actions → General
→ Allow GitHub Actions to create and approve pull requests**.

> Note: Because the workflow uses the built-in `GITHUB_TOKEN`, GitHub does not
> automatically trigger `on: pull_request` CI on the Release PR itself. All
> release checks still run on `main` right before `release-plz release` uploads
> to crates.io.

## Version synchronization

There is one shared release version in `[workspace.package]` in `Cargo.toml`.
All member crates inherit it (`version.workspace = true`), and all four crates
belong to `version_group = "nsh-lottie"` in `release-plz.toml`. Only the root
`nsh-lottie` crate owns the shared `CHANGELOG.md` (with `changelog_include` for
all three adapter crates), the `vX.Y.Z` tag, and the GitHub Release.

Update `release-plz.toml` if a new publishable workspace member is added.

## Dry-run verification

You can test the release gates and Cargo packaging at any time without
publishing via **Actions → Release → Run workflow** with `dry_run = true`
(the default).

## One-time crates.io token setup

1. Open <https://crates.io/settings/tokens> and create a scoped API token:
   - **Scopes**: `publish-new` and `publish-update`
   - **Crate pattern**: `nsh-lottie*`
   - **Expiration**: choose a reasonable lifetime (e.g. 90 days or 1 year) and
     rotate before expiry.
2. In GitHub: **Settings → Environments → New environment → `crates-io`**.
3. Inside the `crates-io` environment, add a secret named
   **`CARGO_REGISTRY_TOKEN`** with the crates.io token value.
4. Test via **Actions → Release → Run workflow** with `dry_run = true`.

> After `0.1.0` is published on crates.io, you can optionally switch from a
> static `CARGO_REGISTRY_TOKEN` to **crates.io Trusted Publishing (OIDC)** by
> registering this GitHub workflow on each crate's crates.io settings page,
> adding `id-token: write` to the `release-plz-release` job, and removing
> `CARGO_REGISTRY_TOKEN`.

> Keep your local `cargo login` only as a manual fallback. Do not commit tokens.

## Manual fallback

If you ever need to publish manually from a clean committed tree:

```sh
cargo publish -p nsh-lottie-android
cargo publish -p nsh-lottie-apple
cargo publish -p nsh-lottie-portable
cargo publish -p nsh-lottie
```

Do not skip the [release gates](ROADMAP.md) or [Android validation](ANDROID-VALIDATION.md).
For upstream documentation, see [release-plz](https://release-plz.dev/).
