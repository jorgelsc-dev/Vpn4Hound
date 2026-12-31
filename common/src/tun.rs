//! TUN interfaces.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

use crate::net::Cidr;
use crate::netlink;

const TUNSETIFF: libc::c_ulong = 0x4004_54ca;
const IFF_TUN_EXCL: i32 = 0x8000;

/// Creates the TUN; dropping the returned file destroys it, which reverts addresses, MTU and state.
pub fn open(name: &str, addresses: &[Cidr], mtu: u32) -> Result<File, String> {
    let explain = |e: io::Error| format!("Cannot create the TUN interface {name}: {e}");
    let file = OpenOptions::new().read(true).write(true).custom_flags(libc::O_NONBLOCK).open("/dev/net/tun").map_err(explain)?;
    // struct ifreq: 16-byte name, then the flags, padded to 40 bytes.
    let mut request = [0u8; 40];
    if name.len() > 15 {
        return Err("Invalid TUN interface name.".into());
    }
    request[..name.len()].copy_from_slice(name.as_bytes());
    // IFF_TUN_EXCL: the kernel refuses (EBUSY) any existing interface of this name, atomically, so we
    // never attach to or reconfigure one we did not create. Not IFF_PERSIST: it dies with the descriptor.
    let flags = (libc::IFF_TUN | libc::IFF_NO_PI | IFF_TUN_EXCL) as u16;
    request[16..18].copy_from_slice(&flags.to_ne_bytes());
    // SAFETY: `request` is a valid, large enough ifreq buffer for the duration of the call.
    if unsafe { libc::ioctl(file.as_raw_fd(), TUNSETIFF as _, request.as_mut_ptr()) } < 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::EBUSY) {
            return Err(format!("Interface {name} already exists; refusing to reuse it. Choose another iface."));
        }
        return Err(explain(error));
    }
    for address in addresses {
        netlink::add_address(name, *address).map_err(explain)?;
    }
    netlink::set_link_up(name, Some(mtu)).map_err(explain)?;
    Ok(file)
}
