# Releasing

The workspace is unreleased and its crates have `publish = false`. There is no
registry publishing job, token, or automatic release on push.

1. Merge releasable changes with Conventional Commit messages such as
   `feat: add Android playback` or `fix: release player on detach`.
2. On GitHub, after the workflow is on the default branch and the project is
   ready, run **Actions → Release Please → Run workflow** on that branch. The
   first release is `0.1.0`; later proposals follow the commit history.
3. Review the proposed changelog, shared version and lockfile. Run
   `mise run ci` on the release branch before merging. Depending on repository
   settings, a PR created with `GITHUB_TOKEN` may not run CI automatically or
   may need manual approval; use the CI workflow's manual dispatch if needed.
4. Merge the reviewed release PR, then run **Release Please** again on the
   default branch. Review and publish the resulting draft GitHub release
   when ready. Do not start the next release until that draft is published.

If GitHub refuses to open the release PR, check **Settings → Actions →
General → Allow GitHub Actions to create and approve pull requests** and any
organization-level restrictions. Do not add a PAT just to bootstrap.

There is one release version, in `[workspace.package]` in `Cargo.toml`. All
members inherit it. Release Please uses its simple strategy with targeted TOML
updates because the Rust workspace strategy expects literal package versions.
The release PR updates the shared version and the explicit workspace packages
in `Cargo.lock`; registry dependency versions stay unchanged. Update the
lockfile selector in `release-please-config.json` if a new member is added.

Registry publishing is a separate, later decision. Follow the [release
gates](ROADMAP.md) before enabling it. For upstream behavior, see
[Release Please Action](https://github.com/googleapis/release-please-action).
