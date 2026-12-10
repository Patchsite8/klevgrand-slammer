//! Static build info for Klevgrand Slammer.

pub const BUILD_VERSION: &str  = "v3.4.4";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a2b87c3593c8";
pub const BUILD_TIMESTAMP: u64 = 1786535728;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Klevgrand Slammer", BUILD_VERSION, BUILD_CHANNEL)
}
