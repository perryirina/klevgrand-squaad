//! Static build info for Klevgrand Squaad.

pub const BUILD_VERSION: &str  = "v2.5.5";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e1c3056ddf56";
pub const BUILD_TIMESTAMP: u64 = 1732272623;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Klevgrand Squaad", BUILD_VERSION, BUILD_CHANNEL)
}
