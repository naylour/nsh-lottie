# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| `0.1.x` | Yes |

## Reporting a vulnerability

Please **do not** report security vulnerabilities through public GitHub issues.

Instead, use **GitHub Private Vulnerability Reporting**:
1. Open the repository's **Security** tab on GitHub.
2. Click **Advisories → Report a vulnerability**.
3. Include affected crate/version, target platform, reproduction steps, and
   impact assessment.

You will receive an acknowledgment as soon as possible, followed by a
coordinated fix and release advisory.

## Security boundaries of `nsh-lottie`

- **No hidden network or filesystem access**: `nsh-lottie` performs no
  telemetry, no implicit HTTP requests, and no arbitrary file reads.
- **Untrusted input defenses**:
  - Inline JSON/bytes enforce a configurable payload limit
    (`DEFAULT_MAX_SOURCE_BYTES`, 8 MiB by default) and UTF-8 validation before
    crossing FFI/JNI.
  - Bundled asset paths reject absolute paths, `..` traversal segments, NUL
    bytes, and URI/drive colons.
- **Reproducible Android binary**: `crates/nsh-lottie-android/android/lottie.dex`
  is built from pinned Maven artifacts verified by SHA-256 checksums in
  `crates/nsh-lottie-android/android/rebuild.sh` and repackaged under
  `com.naylour.nsh.lottie.internal`.
- **FFI safety**: Rust never unwinds panics across JNI boundaries; errors are
  surfaced as typed `LottieError` values without logging raw animation payloads.
