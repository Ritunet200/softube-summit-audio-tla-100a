//! Static build info for Softube Summit Audio Tla 100A.

pub const BUILD_VERSION: &str  = "v2.8.13";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "251285ff4ac2";
pub const BUILD_TIMESTAMP: u64 = 1751721995;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Softube Summit Audio Tla 100A", BUILD_VERSION, BUILD_CHANNEL)
}
