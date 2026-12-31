//! UDP transport that answers through the interface and address each packet arrived at, so replies never
//! follow a policy route of a client that runs on this same host.

use std::io;
use std::mem::{size_of, zeroed, MaybeUninit};
use std::net::{Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6, UdpSocket};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

/// Local side of a received packet.
#[derive(Clone, Copy)]
pub enum Local {
    V4(libc::in_pktinfo),
    V6(libc::in6_pktinfo),
}

pub struct Udp {
    socket: UdpSocket,
    loopback: u32,
}

/// Control buffer large and aligned enough for one packet-information message.
#[repr(align(8))]
struct Control([u8; 64]);

fn check(result: libc::c_int) -> io::Result<libc::c_int> {
    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(result) }
}

fn option(socket: &impl AsRawFd, level: libc::c_int, name: libc::c_int, value: libc::c_int) -> io::Result<()> {
    let (value, size) = (&raw const value, size_of::<libc::c_int>() as libc::socklen_t);
    // SAFETY: `value` points to a c_int that lives through the call.
    check(unsafe { libc::setsockopt(socket.as_raw_fd(), level, name, value.cast(), size) }).map(drop)
}

/// Writes `address` as a C structure and returns its size.
fn encode(address: SocketAddr, storage: &mut libc::sockaddr_storage) -> libc::socklen_t {
    let raw: *mut libc::sockaddr_storage = storage;
    match address {
        SocketAddr::V4(address) => {
            let value = libc::sockaddr_in {
                sin_family: libc::AF_INET as libc::sa_family_t,
                sin_port: address.port().to_be(),
                sin_addr: libc::in_addr { s_addr: u32::from_ne_bytes(address.ip().octets()) },
                sin_zero: [0; 8],
            };
            // SAFETY: sockaddr_storage is large and aligned enough for any socket address.
            unsafe { raw.cast::<libc::sockaddr_in>().write(value) };
            size_of::<libc::sockaddr_in>() as libc::socklen_t
        }
        SocketAddr::V6(address) => {
            let value = libc::sockaddr_in6 {
                sin6_family: libc::AF_INET6 as libc::sa_family_t,
                sin6_port: address.port().to_be(),
                sin6_flowinfo: address.flowinfo(),
                sin6_addr: libc::in6_addr { s6_addr: address.ip().octets() },
                sin6_scope_id: address.scope_id(),
            };
            // SAFETY: as above.
            unsafe { raw.cast::<libc::sockaddr_in6>().write(value) };
            size_of::<libc::sockaddr_in6>() as libc::socklen_t
        }
    }
}

fn decode(storage: &libc::sockaddr_storage) -> Option<SocketAddr> {
    let raw: *const libc::sockaddr_storage = storage;
    match libc::c_int::from(storage.ss_family) {
        libc::AF_INET => {
            // SAFETY: the family says which structure the kernel wrote.
            let value = unsafe { raw.cast::<libc::sockaddr_in>().read() };
            Some(SocketAddrV4::new(value.sin_addr.s_addr.to_ne_bytes().into(), u16::from_be(value.sin_port)).into())
        }
        libc::AF_INET6 => {
            // SAFETY: as above.
            let value = unsafe { raw.cast::<libc::sockaddr_in6>().read() };
            let ip = Ipv6Addr::from(value.sin6_addr.s6_addr);
            Some(SocketAddrV6::new(ip, u16::from_be(value.sin6_port), value.sin6_flowinfo, value.sin6_scope_id).into())
        }
        _ => None,
    }
}

impl Udp {
    /// `[::]` also takes IPv4 clients.
    pub fn bind(address: SocketAddr) -> io::Result<Udp> {
        let family = if address.is_ipv4() { libc::AF_INET } else { libc::AF_INET6 };
        // SAFETY: plain socket creation; the new descriptor gets a single owner.
        let socket = unsafe { OwnedFd::from_raw_fd(check(libc::socket(family, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, 0))?) };
        if address.is_ipv4() {
            option(&socket, libc::IPPROTO_IP, libc::IP_PKTINFO, 1)?;
        } else {
            option(&socket, libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, i32::from(!address.ip().is_unspecified()))?;
            option(&socket, libc::IPPROTO_IPV6, libc::IPV6_RECVPKTINFO, 1)?;
        }
        // SAFETY: a zeroed sockaddr_storage is valid, `encode` fills the part that `size` covers, and the name is C text.
        let loopback = unsafe {
            let mut storage: libc::sockaddr_storage = zeroed();
            let size = encode(address, &mut storage);
            check(libc::bind(socket.as_raw_fd(), (&raw const storage).cast(), size))?;
            libc::if_nametoindex(c"lo".as_ptr())
        };
        Ok(Udp { socket: UdpSocket::from(socket), loopback })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn receive(&self, buffer: &mut [u8]) -> io::Result<(usize, SocketAddr, Local)> {
        let mut storage = MaybeUninit::<libc::sockaddr_storage>::zeroed();
        let mut control = Control([0; 64]);
        let mut part = libc::iovec { iov_base: buffer.as_mut_ptr().cast(), iov_len: buffer.len() };
        // SAFETY: every pointer of the message refers to a live local buffer with its real size. The kernel
        // fills valid control messages, which CMSG_* walk within msg_controllen; their payload type follows
        // from the level and type that were checked.
        let (size, storage, mut local) = unsafe {
            let mut message: libc::msghdr = zeroed();
            message.msg_name = storage.as_mut_ptr().cast();
            message.msg_namelen = size_of::<libc::sockaddr_storage>() as libc::socklen_t;
            message.msg_iov = &raw mut part;
            message.msg_iovlen = 1;
            message.msg_control = control.0.as_mut_ptr().cast();
            message.msg_controllen = control.0.len() as _;
            let size = libc::recvmsg(self.socket.as_raw_fd(), &raw mut message, 0);
            if size < 0 {
                return Err(io::Error::last_os_error());
            }
            let mut local = None;
            let mut header = libc::CMSG_FIRSTHDR(&raw const message);
            while !header.is_null() && message.msg_flags & (libc::MSG_TRUNC | libc::MSG_CTRUNC) == 0 {
                let data = libc::CMSG_DATA(header);
                match ((*header).cmsg_level, (*header).cmsg_type) {
                    (libc::IPPROTO_IP, libc::IP_PKTINFO) => local = Some(Local::V4(data.cast::<libc::in_pktinfo>().read_unaligned())),
                    (libc::IPPROTO_IPV6, libc::IPV6_PKTINFO) => local = Some(Local::V6(data.cast::<libc::in6_pktinfo>().read_unaligned())),
                    _ => {}
                }
                header = libc::CMSG_NXTHDR(&raw const message, header);
            }
            (size as usize, storage.assume_init(), local)
        };
        // Clients on this host already use its routing table: keep the address, do not force the loopback.
        match &mut local {
            Some(Local::V4(info)) if info.ipi_ifindex as u32 == self.loopback => info.ipi_ifindex = 0,
            Some(Local::V6(info)) if info.ipi6_ifindex == self.loopback => info.ipi6_ifindex = 0,
            _ => {}
        }
        let unusable = || io::Error::new(io::ErrorKind::InvalidData, "truncated packet or missing interface information");
        Ok((size, decode(&storage).ok_or_else(unusable)?, local.ok_or_else(unusable)?))
    }

    pub fn send(&self, data: &[u8], to: SocketAddr, from: Local) -> io::Result<()> {
        let mut control = Control([0; 64]);
        let mut part = libc::iovec { iov_base: data.as_ptr().cast_mut().cast(), iov_len: data.len() };
        // SAFETY: as in `receive`; sendmsg does not write through these pointers. The control buffer holds one
        // message of the size written in its header.
        unsafe {
            let mut storage: libc::sockaddr_storage = zeroed();
            let mut message: libc::msghdr = zeroed();
            message.msg_namelen = encode(to, &mut storage);
            message.msg_name = (&raw mut storage).cast();
            message.msg_iov = &raw mut part;
            message.msg_iovlen = 1;
            message.msg_control = control.0.as_mut_ptr().cast();
            message.msg_controllen = control.0.len() as _;
            let header = libc::CMSG_FIRSTHDR(&raw const message);
            let size = match from {
                Local::V4(mut info) => {
                    info.ipi_addr.s_addr = 0;
                    (*header).cmsg_level = libc::IPPROTO_IP;
                    (*header).cmsg_type = libc::IP_PKTINFO;
                    libc::CMSG_DATA(header).cast::<libc::in_pktinfo>().write_unaligned(info);
                    size_of::<libc::in_pktinfo>()
                }
                Local::V6(info) => {
                    (*header).cmsg_level = libc::IPPROTO_IPV6;
                    (*header).cmsg_type = libc::IPV6_PKTINFO;
                    libc::CMSG_DATA(header).cast::<libc::in6_pktinfo>().write_unaligned(info);
                    size_of::<libc::in6_pktinfo>()
                }
            } as libc::c_uint;
            (*header).cmsg_len = libc::CMSG_LEN(size) as _;
            message.msg_controllen = libc::CMSG_SPACE(size) as _;
            if libc::sendmsg(self.socket.as_raw_fd(), &raw const message, 0) < 0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

impl AsRawFd for Udp {
    fn as_raw_fd(&self) -> RawFd {
        self.socket.as_raw_fd()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_come_from_the_address_the_client_used() {
        for (bind, host) in [("0.0.0.0:0", "127.0.0.7"), ("[::]:0", "::1")] {
            let Ok(server) = Udp::bind(bind.parse().unwrap()) else {
                assert!(host == "::1" && !std::path::Path::new("/proc/sys/net/ipv6").exists());
                continue;
            };
            let client = UdpSocket::bind((if host == "::1" { "::1" } else { "127.0.0.1" }, 0)).unwrap();
            client.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            // A connected socket only accepts replies from the address it wrote to.
            client.connect((host, server.local_addr().unwrap().port())).unwrap();
            let mut buffer = [0u8; 64];
            assert_eq!(server.receive(&mut buffer).err().unwrap().kind(), io::ErrorKind::WouldBlock);
            client.send(b"ping").unwrap();
            let [ready] = vpn4hound_common::process::wait_readable([server.as_raw_fd()], std::time::Duration::from_secs(5));
            assert!(ready);
            let (size, from, local) = server.receive(&mut buffer).unwrap();
            assert_eq!((&buffer[..size], from), (&b"ping"[..], client.local_addr().unwrap()));
            server.send(b"pong", from, local).unwrap();
            assert_eq!(client.recv(&mut buffer).unwrap(), 4);
            let mut small = [0u8; 2];
            client.send(b"too long").unwrap();
            vpn4hound_common::process::wait_readable([server.as_raw_fd()], std::time::Duration::from_secs(5));
            assert_eq!(server.receive(&mut small).err().unwrap().kind(), io::ErrorKind::InvalidData);
        }
    }
}
