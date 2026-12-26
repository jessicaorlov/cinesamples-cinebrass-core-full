//! Static build info for Cinesamples Cinebrass Core Full.

pub const BUILD_VERSION: &str  = "v3.7.15";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a2934b80616c";
pub const BUILD_TIMESTAMP: u64 = 1705561062;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cinesamples Cinebrass Core Full", BUILD_VERSION, BUILD_CHANNEL)
}
