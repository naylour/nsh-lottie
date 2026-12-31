//! Portable backend boundary for a renderer shared across NSH targets.
//!
//! The renderer will be selected after testing candidate engines in actual NSH hosts.

/// Human-readable identifier for the reserved portable backend.
pub const BACKEND_NAME: &str = "portable";
