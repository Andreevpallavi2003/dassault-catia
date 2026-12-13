//! Static build info for Dassault Catia.

pub const BUILD_VERSION: &str  = "v2.0.5";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "4950419b68a1";
pub const BUILD_TIMESTAMP: u64 = 1768043526;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Dassault Catia", BUILD_VERSION, BUILD_CHANNEL)
}
