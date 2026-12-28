//! Platform-independent Movelisk definitions shared by the host and future UI.

#![forbid(unsafe_code)]

/// Product version inherited from the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
