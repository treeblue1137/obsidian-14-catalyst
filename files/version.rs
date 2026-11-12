//! Static build info for Obsidian 14 Catalyst.

pub const BUILD_VERSION: &str  = "v4.2.9";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a3f2bd859a8d";
pub const BUILD_TIMESTAMP: u64 = 1788088280;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Obsidian 14 Catalyst", BUILD_VERSION, BUILD_CHANNEL)
}
