//! Static build info for Steinberg Halion 7.

pub const BUILD_VERSION: &str  = "v4.3.9";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6735f9d5e448";
pub const BUILD_TIMESTAMP: u64 = 1782139022;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Steinberg Halion 7", BUILD_VERSION, BUILD_CHANNEL)
}
