//! Static build info for Lepton Ai.

pub const BUILD_VERSION: &str  = "v3.9.23";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "fe955333dda9";
pub const BUILD_TIMESTAMP: u64 = 1704900935;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Lepton Ai", BUILD_VERSION, BUILD_CHANNEL)
}
