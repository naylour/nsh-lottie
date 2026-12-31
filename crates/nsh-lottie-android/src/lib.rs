//! Android native view adapter for NSH 0.12 and Airbnb Lottie Android 6.7.1.

pub mod bridge;

#[cfg(target_os = "android")]
mod player;

/// Name of the Android component registered with the NSH host.
pub const COMPONENT: &str = "com.naylour.nsh.lottie";

#[cfg(target_os = "android")]
pub use player::register;
