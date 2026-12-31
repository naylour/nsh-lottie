//! Lottie animation source definitions, validation, and deterministic cache keys.

use std::borrow::Cow;

use serde_json::{Value, json};

use crate::error::LottieError;

/// Default maximum source payload size (8 MiB) enforced before crossing the native bridge.
pub const DEFAULT_MAX_SOURCE_BYTES: usize = 8 * 1024 * 1024;

/// Controls composition caching on backends that support it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CachePolicy {
    /// Compute a deterministic FNV-1a 64-bit key from the source identity/content.
    #[default]
    Auto,
    /// Use an explicit caller-provided cache key.
    Key(String),
    /// Disable composition caching for this player.
    Disabled,
}

/// Input source for a Lottie composition.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LottieSource<'a> {
    /// Self-contained Lottie JSON text.
    Json(Cow<'a, str>),
    /// Self-contained UTF-8 Lottie JSON bytes.
    JsonBytes(Cow<'a, [u8]>),
    /// Relative path to an animation bundled in platform assets (e.g. `animations/pulse.json`).
    Asset(Cow<'a, str>),
}

impl<'a> LottieSource<'a> {
    /// Creates an inline JSON string source.
    pub fn json(json: impl Into<Cow<'a, str>>) -> Self {
        Self::Json(json.into())
    }

    /// Creates an inline UTF-8 JSON byte slice source.
    pub fn bytes(bytes: impl Into<Cow<'a, [u8]>>) -> Self {
        Self::JsonBytes(bytes.into())
    }

    /// Creates a bundled platform asset path source.
    pub fn asset(path: impl Into<Cow<'a, str>>) -> Self {
        Self::Asset(path.into())
    }

    /// Validates source size and safety boundaries without parsing the full Lottie schema.
    pub fn validate(&self, max_bytes: usize) -> Result<(), LottieError> {
        match self {
            Self::Json(text) => {
                if text.len() > max_bytes {
                    return Err(LottieError::PayloadTooLarge {
                        actual_bytes: text.len(),
                        max_bytes,
                    });
                }
                if text.trim().is_empty() {
                    return Err(LottieError::InvalidComposition("empty JSON input".into()));
                }
                Ok(())
            }
            Self::JsonBytes(bytes) => {
                if bytes.len() > max_bytes {
                    return Err(LottieError::PayloadTooLarge {
                        actual_bytes: bytes.len(),
                        max_bytes,
                    });
                }
                let text = std::str::from_utf8(bytes).map_err(|_| {
                    LottieError::InvalidComposition("JSON bytes are not valid UTF-8".into())
                })?;
                if text.trim().is_empty() {
                    return Err(LottieError::InvalidComposition("empty JSON input".into()));
                }
                Ok(())
            }
            Self::Asset(path) => validate_asset_path(path),
        }
    }

    /// Serializes the source into the native `"source"` prop payload.
    pub(crate) fn to_prop_json(
        &self,
        cache: &CachePolicy,
        max_bytes: usize,
    ) -> Result<Value, LottieError> {
        self.validate(max_bytes)?;

        let (kind, data, hash_prefix, hash_bytes) = match self {
            Self::Json(text) => ("json", text.as_ref(), "json:", text.as_bytes()),
            Self::JsonBytes(bytes) => {
                // SAFETY/NOTE: validated as UTF-8 in `self.validate`.
                let text = std::str::from_utf8(bytes).map_err(|_| {
                    LottieError::InvalidComposition("JSON bytes are not valid UTF-8".into())
                })?;
                ("json", text, "json:", bytes.as_ref())
            }
            Self::Asset(path) => ("asset", path.as_ref(), "asset:", path.as_bytes()),
        };

        let cache_key = match cache {
            CachePolicy::Auto => Some(prefixed_fnv1a64_hex(hash_prefix, hash_bytes)),
            CachePolicy::Key(key) if !key.trim().is_empty() => Some(key.clone()),
            CachePolicy::Key(_) | CachePolicy::Disabled => None,
        };

        let mut obj = json!({
            "kind": kind,
            "data": data,
            "maxBytes": max_bytes,
        });
        if let Some(key) = cache_key {
            obj["cacheKey"] = Value::String(key);
        }
        Ok(obj)
    }
}

fn validate_asset_path(path: &str) -> Result<(), LottieError> {
    if path.trim().is_empty() {
        return Err(LottieError::InvalidParameter("asset path is empty".into()));
    }
    if path.starts_with('/') || path.starts_with('\\') || path.contains('\0') {
        return Err(LottieError::InvalidParameter(
            "asset path must be a relative path without null bytes".into(),
        ));
    }
    if path
        .split(['/', '\\'])
        .any(|segment| segment == ".." || segment.contains(':'))
    {
        return Err(LottieError::InvalidParameter(
            "asset path must not escape the bundle root".into(),
        ));
    }
    Ok(())
}

/// Computes a deterministic 64-bit FNV-1a digest formatted as 16 lowercase hex chars.
pub fn fnv1a64_hex(bytes: &[u8]) -> String {
    let hash = fnv1a64_update(FNV_OFFSET_BASIS, bytes);
    format!("{hash:016x}")
}

fn prefixed_fnv1a64_hex(prefix: &str, bytes: &[u8]) -> String {
    let hash = fnv1a64_update(FNV_OFFSET_BASIS, prefix.as_bytes());
    let hash = fnv1a64_update(hash, bytes);
    let mut out = String::with_capacity(prefix.len() + 16);
    out.push_str(prefix);
    use std::fmt::Write;
    let _ = write!(&mut out, "{hash:016x}");
    out
}

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

#[inline]
fn fnv1a64_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}
