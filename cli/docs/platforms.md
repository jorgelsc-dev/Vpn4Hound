# Platform support matrix

| Capability | Linux | Windows | Other systems |
|---|---|---|---|
| Full tunnel | Supported through the Linux TUN/netlink adapter | Fails before changing host resources; Wintun/API backend pending | Unsupported |
| Isolated SOCKS | Supported through a Linux network namespace | Fails before changing host resources | Unsupported |
| IPv4 transport | Supported | Not claimed | Not claimed |
| IPv6 transport | Client plumbing published; compatible server gateway required | Not claimed | Not claimed |

The client does not emulate a Windows or non-Linux tunnel with shell commands. A future
Windows backend must use an official virtual-interface API/driver, have an explicit capability
check, and own every resource it creates so rollback is testable. Until then, the failure is
intentional and happens before TUN, routes, DNS or namespaces are changed.
