//! Public entry point for Lottie playback in Native Shell.
//!
//! This workspace currently provides build boundaries only. Renderer integration
//! and the public playback API will land with the first verified adapter.

// Link only the selected scaffold crates. Replace these imports with adapter
// entry points as their implementations land.
#[cfg(all(feature = "android", target_os = "android"))]
use nsh_lottie_android as _;
#[cfg(all(feature = "apple", any(target_os = "ios", target_os = "macos")))]
use nsh_lottie_apple as _;
#[cfg(feature = "portable")]
use nsh_lottie_portable as _;
