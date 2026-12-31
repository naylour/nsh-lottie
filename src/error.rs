//! Typed error types for `nsh-lottie`.

use std::{error::Error, fmt};

use crate::backend::Backend;

/// The requested renderer is not built for this target and feature set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedBackend {
    /// The caller's renderer selection.
    pub requested: Backend,
}

impl fmt::Display for UnsupportedBackend {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Lottie renderer {:?} is not available on this target with the enabled Cargo features",
            self.requested
        )
    }
}

impl Error for UnsupportedBackend {}

/// Categorized, recoverable error returned by configuration or native playback.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LottieError {
    /// The requested backend is not compiled for this target/feature combination.
    UnsupportedBackend(UnsupportedBackend),
    /// The supplied Lottie JSON/bytes could not be parsed as a valid composition.
    InvalidComposition(String),
    /// A caller-provided parameter (speed, progress, path, etc.) is invalid.
    InvalidParameter(String),
    /// A referenced bundled asset or external resource could not be found.
    ResourceMissing(String),
    /// The source payload exceeds the configured safety byte limit.
    PayloadTooLarge {
        /// Actual byte length of the source payload.
        actual_bytes: usize,
        /// Configured maximum byte length.
        max_bytes: usize,
    },
    /// A failure occurred across the platform bridge (e.g. JNI or missing DEX).
    NativeBridge(String),
    /// The active backend does not support the requested capability.
    UnsupportedFeature(String),
}

impl LottieError {
    /// Maps a categorized native error string into a [`LottieError`].
    ///
    /// Recognized prefixes are `invalid_composition:`, `resource_missing:`,
    /// `oversize:`, `invalid_parameter:`, `unsupported_feature:`, and
    /// `native_bridge:`. Unprefixed messages become [`LottieError::NativeBridge`].
    pub fn from_native_message(message: &str) -> Self {
        let trimmed = message.trim();
        if let Some(rest) = trimmed.strip_prefix("invalid_composition:") {
            Self::InvalidComposition(rest.trim().to_owned())
        } else if let Some(rest) = trimmed.strip_prefix("resource_missing:") {
            Self::ResourceMissing(rest.trim().to_owned())
        } else if let Some(rest) = trimmed.strip_prefix("invalid_parameter:") {
            Self::InvalidParameter(rest.trim().to_owned())
        } else if let Some(rest) = trimmed.strip_prefix("unsupported_feature:") {
            Self::UnsupportedFeature(rest.trim().to_owned())
        } else if let Some(rest) = trimmed.strip_prefix("native_bridge:") {
            Self::NativeBridge(rest.trim().to_owned())
        } else if let Some(rest) = trimmed.strip_prefix("oversize:") {
            let mut parts = rest.trim().split('/');
            let actual = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let max = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            Self::PayloadTooLarge {
                actual_bytes: actual,
                max_bytes: max,
            }
        } else if trimmed.is_empty() {
            Self::NativeBridge("Lottie playback failed".to_owned())
        } else {
            Self::NativeBridge(trimmed.to_owned())
        }
    }

    /// Returns a compact, redacted error message suitable for logs and UI handlers.
    pub fn message(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for LottieError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedBackend(err) => err.fmt(formatter),
            Self::InvalidComposition(msg) => write!(formatter, "invalid Lottie composition: {msg}"),
            Self::InvalidParameter(msg) => write!(formatter, "invalid Lottie parameter: {msg}"),
            Self::ResourceMissing(msg) => write!(formatter, "missing Lottie resource: {msg}"),
            Self::PayloadTooLarge {
                actual_bytes,
                max_bytes,
            } => write!(
                formatter,
                "Lottie payload ({actual_bytes} bytes) exceeds limit ({max_bytes} bytes)"
            ),
            Self::NativeBridge(msg) => write!(formatter, "Lottie native bridge error: {msg}"),
            Self::UnsupportedFeature(msg) => write!(formatter, "unsupported Lottie feature: {msg}"),
        }
    }
}

impl Error for LottieError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::UnsupportedBackend(err) => Some(err),
            _ => None,
        }
    }
}

impl From<UnsupportedBackend> for LottieError {
    fn from(value: UnsupportedBackend) -> Self {
        Self::UnsupportedBackend(value)
    }
}
