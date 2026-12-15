//! Static build info for Impact Soundworks Ventus Winds.

pub const BUILD_VERSION: &str  = "v1.6.13";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "182ec146dd5f";
pub const BUILD_TIMESTAMP: u64 = 1700842850;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Impact Soundworks Ventus Winds", BUILD_VERSION, BUILD_CHANNEL)
}
