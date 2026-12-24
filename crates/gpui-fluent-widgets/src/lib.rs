//! Cross-platform Windows 11 Fluent Design component library for GPUI `0.3.0`.
//!
//! Independent Rust/GPUI implementation licensed under MIT.

pub mod common;
pub mod components;
pub mod prelude;

pub use common::*;
pub use components::*;

/// Semantic version string of `gpui-fluent-widgets` (matches `Cargo.toml`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Structured Semantic Versioning metadata for `gpui-fluent-widgets`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibraryVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub pre: &'static str,
}

impl LibraryVersion {
    /// Returns the full SemVer string (e.g. `"0.1.0"`).
    pub const fn as_str(self) -> &'static str {
        VERSION
    }
}

/// Returns the compile-time library version string (e.g. `"0.1.0"`).
pub const fn version() -> &'static str {
    VERSION
}

/// Returns parsed Semantic Versioning components (`major`, `minor`, `patch`, `pre`).
pub fn version_info() -> LibraryVersion {
    let major = env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap_or(0);
    let minor = env!("CARGO_PKG_VERSION_MINOR").parse().unwrap_or(0);
    let patch = env!("CARGO_PKG_VERSION_PATCH").parse().unwrap_or(0);
    let pre = env!("CARGO_PKG_VERSION_PRE");
    LibraryVersion {
        major,
        minor,
        patch,
        pre,
    }
}
