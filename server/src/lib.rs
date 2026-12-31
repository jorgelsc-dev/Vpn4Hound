//! VPN server, traffic inspection and web control panel. Linux only.

pub mod analyst;
pub mod assistant;
pub mod bounded;
pub mod capture;
pub mod changes;
pub mod cli;
pub mod db;
pub mod diagnostics;
pub mod events;
pub mod evidence;
pub mod files;
pub mod mitm;
pub mod packet;
pub mod panel_tls;
pub mod policy;
pub mod security;
pub mod snapshots;
pub mod sniffer;
#[cfg(test)]
pub mod testkit;
pub mod tls_hello;
pub mod tunnel;
pub mod web;

/// Every failure here ends up as a sentence for the operator.
pub type Res<T> = Result<T, String>;
