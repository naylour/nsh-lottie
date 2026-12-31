# Releasing

The workspace is configured for `0.1.0` publication (`publish = true`) across
all four crates. All internal workspace dependencies declare matching explicit
versions alongside their local `path` entries so `cargo publish` can resolve
them on crates.io.

## GitHub release workflow (Release Please)

1. Merge releasable changes to `main` with Conventional Commit messages such as
   `feat(android): add native Lottie playback` or `fix(android): pause on detach`.
2. On GitHub, run **Actions → Release Please → Run workflow** on the default
   branch. The first release tag is `v0.1.0`; later proposals follow the commit
   history.
3. Review the proposed changelog, shared version, `[workspace.dependencies]`
   versions, and `Cargo.lock`. Run `mise run ci` on the release branch before
   merging. Depending on repository settings, a PR created with `GITHUB_TOKEN`
   may not trigger CI automatically; use manual workflow dispatch if needed.
4. Merge the reviewed release PR, then run **Release Please** again on the
   default branch. Review the resulting draft GitHub release (you can add a
   short human-written summary above the generated changelog — e.g. supported
   platforms, Airbnb Lottie version, and APK footprint highlights) and click
   **Publish release**. Publishing the release automatically triggers
   **Actions → Publish crates.io**.

If GitHub refuses to open the release PR, check **Settings → Actions →
General → Allow GitHub Actions to create and approve pull requests** and any
organization-level restrictions. Do not add a PAT just to bootstrap.

## Version synchronization

There is one release version, in `[workspace.package]` in `Cargo.toml`. All
members inherit it. Release Please uses its `simple` strategy with targeted
TOML updates in `release-please-config.json` to keep:
- `Cargo.toml` → `workspace.package.version`
- `Cargo.toml` → `workspace.dependencies.nsh-lottie-{android,apple,portable}.version`
- `Cargo.lock` → the four workspace packages

Registry dependency versions stay unchanged. Update the selector in
`release-please-config.json` if a new member is added.

## Automated crates.io publishing (GitHub Actions)

[`.github/workflows/publish.yml`](../.github/workflows/publish.yml) runs on:
- **`release: published`** (live upload after all gates pass), or
- **`workflow_dispatch`** (defaults to `dry_run = true` so you can test the
  full pipeline without uploading).

Before uploading, the workflow enforces:
1. Full `mise run ci` + `--no-default-features` Clippy on Linux, macOS, and Windows.
2. Android cross-compile Clippy (`aarch64-linux-android`) and presence of
   `lottie.dex`, `LICENSE-DEPENDENCIES.txt`, `LottiePlayer.java`, `rules.pro`,
   and `rebuild.sh`.
3. Exact version alignment between `[workspace.package]`, `[workspace.dependencies]`,
   and the published GitHub release tag (`v<version>`).
4. Idempotent dependency-order upload (`nsh-lottie-android`, `nsh-lottie-apple`,
   `nsh-lottie-portable`, wait for crates.io visibility, then `nsh-lottie`).

### One-time token setup

1. Open <https://crates.io/settings/tokens> and create a scoped API token:
   - **Scopes**: `publish-new` and `publish-update`
   - **Crate pattern**: `nsh-lottie*`
   - **Expiration**: choose a reasonable lifetime (e.g. 90 days or 1 year) and rotate before expiry.
2. In GitHub: **Settings → Environments → New environment → `crates-io`**.
   (Optionally add yourself as a required reviewer so every live publish needs
   one-click approval.)
3. Inside the `crates-io` environment, add a secret named **`CARGO_REGISTRY_TOKEN`**
   with the crates.io token value.
4. Test via **Actions → Publish crates.io → Run workflow** with `dry_run = true`.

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
For upstream Release Please behavior, see
[Release Please Action](https://github.com/googleapis/release-please-action).
