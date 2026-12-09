//! Static build info for Itk Snap.

pub const BUILD_VERSION: &str  = "v1.9.17";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "1cc7c5d0ba28";
pub const BUILD_TIMESTAMP: u64 = 1791722885;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Itk Snap", BUILD_VERSION, BUILD_CHANNEL)
}
