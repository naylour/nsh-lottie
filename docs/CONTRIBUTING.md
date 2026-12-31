# Git and contribution workflow

The maintainer owns release decisions and reviews every merge. The initial workflow rules were co-authored with LOVE (ChatGPT).

## Branches

- `main` is the integration branch. The only direct commit is the initial scaffold; later changes land via pull requests after maintainer review.
- Create one branch from the latest `main` for one coherent task. Use lowercase kebab-case: `feat/android-backend`, `feat/portable-renderer`, `feat/apple-backend`, `fix/android-lifecycle`, `docs/backend-api`, `chore/toolchain`.
- Never combine unrelated platform work, UI changes or refactors in one branch. Do not mix a new renderer with a toolchain upgrade. Preserve uncommitted changes belonging to others; do not reset, rebase or force-push shared history without explicit authorization.
- Before a feature: inspect status, current branch and relevant spec; sync with main when remote exists. Use `git switch -c feat/<task>`. Keep the branch until maintainer review, then request approval for merge. No unattended merges, pushes, tags or releases.

## Commit format

Follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<optional-scope>): <imperative English description>

[optional body: motivation and important tradeoffs]

[optional footers: BREAKING CHANGE: ..., Co-authored-by: ...]
```

| Type | Meaning |
| --- | --- |
| feat | New public capability |
| fix | Bug fix |
| perf | Measured performance improvement |
| refactor | Internal restructuring without behavior change |
| test | Tests only |
| docs | Documentation only |
| build | Build/dependency configuration |
| ci | CI/release workflow |
| style | Formatting only |
| chore | Maintenance/bootstrap |
| revert | Revert an identified change |

Scopes are optional; use meaningful ones like `android`, `apple`, `portable`, `api`, `ci`. Write a concise present-tense subject, no period; aim for 72 characters. Use `!` and a `BREAKING CHANGE:` footer for incompatible public API or behavior. Do not use type/scope just to manipulate release version. One commit = one understandable change. Do not claim tests or authorship that did not happen.

Examples:
- `chore: initialize nsh-lottie workspace`
- `feat(android): add native Lottie playback`
- `feat(portable): add Rust renderer adapter`
- `fix(android): cancel animation when detached`
- `docs: document backend capabilities`

## Review and merge

1. Read the relevant docs. Keep implementation, tests and docs aligned.
2. Run `mise run ci` and target-specific checks; explicitly record what was not testable.
3. Review `git diff` and `git diff --staged`. Stage only task files, no credentials, local caches, or build outputs.
4. Commit after authorization; use a clear PR title and summary of intent, changes, tests and limitations. Push/open PR only when authorized. Never sign a CLA, approve reviewer checklist or merge on behalf of the maintainer without instruction.
5. The maintainer reviews and merges. Preserve Conventional Commit subjects in the final history so Release Please can infer version bumps. Do not edit release version/lock manually outside the documented release workflow.

See [RELEASING.md](RELEASING.md) for release preparation. This workflow applies equally to manual and AI-assisted development.
