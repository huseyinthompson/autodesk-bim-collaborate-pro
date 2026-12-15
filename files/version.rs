//! Static build info for Autodesk Bim Collaborate Pro.

pub const BUILD_VERSION: &str  = "v2.0.17";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d98211de320a";
pub const BUILD_TIMESTAMP: u64 = 1725157528;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Autodesk Bim Collaborate Pro", BUILD_VERSION, BUILD_CHANNEL)
}
