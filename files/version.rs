//! Static build info for Vienna Symphonic Library Synchron Strings Pro.

pub const BUILD_VERSION: &str  = "v1.1.14";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "ec3d2ccf35f1";
pub const BUILD_TIMESTAMP: u64 = 1759753494;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vienna Symphonic Library Synchron Strings Pro", BUILD_VERSION, BUILD_CHANNEL)
}
