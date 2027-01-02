//! Code shared by `vpn4hound-cli` and `vpn4hound-server`: wire protocol, control envelopes,
//! rtnetlink, address checks, HTTPS downloads and self-update.

pub mod contracts;
pub mod crypto;
pub mod fetch;
pub mod net;
pub mod netlink;
pub mod process;
pub mod profile;
pub mod tun;
pub mod updates;

/// Release version, or `dev` for a source build.
pub const VERSION: &str = match option_env!("VPN4HOUND_VERSION") {
    Some(version) => version,
    None => "dev",
};
