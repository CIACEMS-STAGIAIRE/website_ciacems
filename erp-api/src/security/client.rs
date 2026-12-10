use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::{
    extract::{ConnectInfo, FromRef, FromRequestParts},
    http::{HeaderMap, Request, header, request::Parts},
};

use crate::state::AppState;

/// Client IP. Behind a reverse proxy (Traefik), the proxy appends the real client
/// address to X-Forwarded-For; only the entries added by our own proxies are trusted,
/// counted from the right. A client cannot spoof it by sending its own header.
fn resolve_ip(headers: &HeaderMap, peer: Option<IpAddr>, trusted_hops: usize) -> IpAddr {
    let fallback = peer.unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    if trusted_hops == 0 {
        return fallback;
    }
    let chain: Vec<IpAddr> = headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    if chain.len() >= trusted_hops {
        chain[chain.len() - trusted_hops]
    } else {
        fallback
    }
}

fn peer_ip(ext: &axum::http::Extensions) -> Option<IpAddr> {
    ext.get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip())
}

pub fn client_ip<B>(req: &Request<B>, trusted_hops: usize) -> IpAddr {
    resolve_ip(req.headers(), peer_ip(req.extensions()), trusted_hops)
}

/// IP and browser of the caller, for limits and the audit log.
#[derive(Clone, Debug)]
pub struct Client {
    pub ip: IpAddr,
    pub user_agent: String,
}

impl<S> FromRequestParts<S> for Client
where
    S: Send + Sync,
    AppState: FromRef<S>,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app = AppState::from_ref(state);
        let ip = resolve_ip(&parts.headers, peer_ip(&parts.extensions), app.config.trusted_proxy_hops);
        let user_agent = parts
            .headers
            .get(header::USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .chars()
            .take(300)
            .collect();
        Ok(Client { ip, user_agent })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn ignores_forwarded_header_without_proxy() {
        let mut h = HeaderMap::new();
        h.insert("x-forwarded-for", HeaderValue::from_static("1.2.3.4"));
        let peer = Some("9.9.9.9".parse().unwrap());
        assert_eq!(resolve_ip(&h, peer, 0).to_string(), "9.9.9.9");
    }

    #[test]
    fn takes_the_address_added_by_our_proxy() {
        let mut h = HeaderMap::new();
        // The client tried to spoof 6.6.6.6; Traefik appended the real 1.2.3.4.
        h.insert("x-forwarded-for", HeaderValue::from_static("6.6.6.6, 1.2.3.4"));
        let peer = Some("172.18.0.2".parse().unwrap());
        assert_eq!(resolve_ip(&h, peer, 1).to_string(), "1.2.3.4");
    }
}
