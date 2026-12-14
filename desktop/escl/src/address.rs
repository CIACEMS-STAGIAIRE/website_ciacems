use std::net::Ipv4Addr;

use crate::{Error, Result};

/// `http://<hôte>` pour une imprimante du réseau local : une IPv4 privée
/// (10/8, 172.16/12, 192.168/16, 169.254/16) ou un nom en `.local` (Bonjour).
pub fn base_url(input: &str) -> Result<String> {
    let refuse = || Error::Address(input.trim().to_string());
    let host = input.trim();
    let host = host.strip_prefix("http://").unwrap_or(host);
    let host = host.strip_suffix('/').unwrap_or(host);
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return if ip.is_private() || ip.is_link_local() {
            Ok(format!("http://{ip}"))
        } else {
            Err(refuse())
        };
    }
    let name = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();
    let labels = name.strip_suffix(".local").ok_or_else(refuse)?;
    let valid = |l: &str| {
        !l.is_empty() && l.len() <= 63 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    if labels.split('.').all(valid) {
        Ok(format!("http://{name}"))
    } else {
        Err(refuse())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepte_les_adresses_du_bureau() {
        assert_eq!(base_url("192.168.1.4").unwrap(), "http://192.168.1.4");
        assert_eq!(base_url(" 10.0.0.25 ").unwrap(), "http://10.0.0.25");
        assert_eq!(base_url("172.20.3.4").unwrap(), "http://172.20.3.4");
        assert_eq!(base_url("169.254.10.1").unwrap(), "http://169.254.10.1");
        assert_eq!(
            base_url("http://192.168.1.4/").unwrap(),
            "http://192.168.1.4"
        );
        assert_eq!(
            base_url("HP24FBE3972786.local.").unwrap(),
            "http://hp24fbe3972786.local"
        );
    }

    #[test]
    fn refuse_tout_le_reste() {
        for bad in [
            "",
            "8.8.8.8",
            "127.0.0.1",
            "0.0.0.0",
            "172.32.0.1",
            "192.169.1.1",
            "erp.ciacems.net",
            "localhost",
            "192.168.1.4:8080",
            "192.168.1.4/eSCL",
            "https://192.168.1.4",
            "user@192.168.1.4",
            "évil.local",
            ".local",
            "a b.local",
            "::1",
            "[fe80::1]",
        ] {
            assert!(
                matches!(base_url(bad), Err(Error::Address(_))),
                "{bad} devrait être refusée"
            );
        }
    }
}
