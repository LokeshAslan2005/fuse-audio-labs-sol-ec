//! Static build info for Fuse Audio Labs Sol Ec.

pub const BUILD_VERSION: &str  = "v3.9.5";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "1ab3f5d16212";
pub const BUILD_TIMESTAMP: u64 = 1704825302;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fuse Audio Labs Sol Ec", BUILD_VERSION, BUILD_CHANNEL)
}
