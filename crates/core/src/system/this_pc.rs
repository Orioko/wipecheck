use std::env;
use std::net::{IpAddr, UdpSocket};

/// Endings that Windows and home routers add to the names of computers.
const LOCAL_ENDINGS: [&str; 4] = [".local", ".lan", ".home", ".localdomain"];

/// Windows gives a port only on an address of its own. Nothing is sent.
fn is_own_address(host: &str) -> bool {
    host.parse::<IpAddr>().is_ok_and(|address| UdpSocket::bind((address, 0)).is_ok())
}

fn is_own_name(host: &str) -> bool {
    let name = LOCAL_ENDINGS.iter().find_map(|ending| host.strip_suffix(ending)).unwrap_or(host);
    env::var("COMPUTERNAME").is_ok_and(|own| own.to_lowercase() == name)
}

/// Whether an address on the network leads back to this PC.
pub fn is_this_pc(host: &str) -> bool {
    let host = host.to_lowercase();
    let is_loopback = matches!(host.as_str(), "" | "localhost" | "0.0.0.0" | "::1") || host.starts_with("127.");
    is_loopback || host.ends_with(".localhost") || is_own_name(&host) || is_own_address(&host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_pc_has_many_names() {
        for host in ["LocalHost", "127.0.0.1", "127.1.2.3", "::1", "app.localhost", "0.0.0.0"] {
            assert!(is_this_pc(host), "{host}");
        }
        let own = env::var("COMPUTERNAME").unwrap();
        assert!(is_this_pc(&own) && is_this_pc(&format!("{own}.local")));
        // Addresses from the range for documentation belong to nobody.
        for host in ["example.com", "nas", "nas.local", "192.0.2.5", "2001:db8::1", &format!("{own}.example.com")] {
            assert!(!is_this_pc(host), "{host}");
        }
    }

    #[test]
    fn the_address_in_the_home_network_is_known() {
        // Connecting a datagram socket only chooses the address to send from.
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
        if socket.connect("192.0.2.1:9").is_ok() {
            assert!(is_this_pc(&socket.local_addr().unwrap().ip().to_string()));
        }
    }
}
