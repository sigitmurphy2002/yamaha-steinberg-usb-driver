//! Static build info for Yamaha Steinberg Usb Driver.

pub const BUILD_VERSION: &str  = "v3.1.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "166f01d80b24";
pub const BUILD_TIMESTAMP: u64 = 1700952205;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Yamaha Steinberg Usb Driver", BUILD_VERSION, BUILD_CHANNEL)
}
