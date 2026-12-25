use std::net::IpAddr;

use mdns_sd::{ServiceDaemon, ServiceInfo};

/// Lowercase letters, digits and dashes only, at most 50 characters, as a `.local` label.
pub fn host_label(hostname: &str) -> String {
    let base = hostname.split('.').next().unwrap_or_default();
    let mut label = String::new();
    for c in base.chars().flat_map(char::to_lowercase) {
        let c = if c.is_ascii_alphanumeric() { c } else { '-' };
        if !(c == '-' && label.ends_with('-')) {
            label.push(c);
        }
    }
    let label: String = label.trim_matches('-').chars().take(50).collect();
    let label = label.trim_end_matches('-');
    if label.is_empty() {
        "computer".into()
    } else {
        label.into()
    }
}

/// Keeps `rc4-<label>.local` and the `_rc4._tcp` service answered while alive.
pub struct Announcement {
    daemon: ServiceDaemon,
    host: String,
}

impl Announcement {
    /// `rc4-<label>.local`, without the trailing dot.
    pub fn host(&self) -> &str {
        &self.host
    }
}

impl Drop for Announcement {
    fn drop(&mut self) {
        let _ = self.daemon.shutdown();
    }
}

/// `None` when multicast is unavailable (no network, or Local Network access refused); the QR
/// carries the IP anyway.
pub fn announce(hostname: &str, port: u16, ips: &[IpAddr]) -> Option<Announcement> {
    register(hostname, port, ips)
        .inspect_err(|e| log::warn!("no .local address, phones need the IP: {e}"))
        .ok()
}

fn register(hostname: &str, port: u16, ips: &[IpAddr]) -> Result<Announcement, mdns_sd::Error> {
    let host = format!("rc4-{}.local", host_label(hostname));
    let daemon = ServiceDaemon::new()?;
    let info = ServiceInfo::new(
        "_rc4._tcp.local.",
        &host_label(hostname),
        &format!("{host}."),
        ips,
        port,
        None,
    )?;
    daemon.register(info)?;
    Ok(Announcement { daemon, host })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_from_hostname() {
        assert_eq!(
            host_label("Mykhailo's MacBook Pro"),
            "mykhailo-s-macbook-pro"
        );
        assert_eq!(host_label("desk.local"), "desk");
        assert_eq!(host_label("--Ünïcode--"), "n-code");
        assert_eq!(host_label("..."), "computer");
        assert_eq!(host_label(&"a".repeat(80)).len(), 50);
    }
}
