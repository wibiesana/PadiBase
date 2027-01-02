//! Outbound HTTP guard (SSRF protection) for `ctx.http` (JS functions) and HTTP cron jobs.
//!
//! By default requests to loopback, private (RFC 1918), link-local (cloud metadata
//! `169.254.169.254`), CGNAT, unique-local IPv6 and multicast/unspecified addresses are blocked.
//! Relative URLs (`/api/...`) used for self-calls are exempt. Set
//! `HTTP_ALLOW_PRIVATE_NETWORKS=true` to disable the guard (e.g. to call an internal service).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use super::env::Env;

pub fn allow_private_networks() -> bool {
    Env::get_bool("HTTP_ALLOW_PRIVATE_NETWORKS", false)
}

fn is_blocked_v4(v4: Ipv4Addr) -> bool {
    let o = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        // CGNAT 100.64.0.0/10
        || (o[0] == 100 && (o[1] & 0xc0) == 64)
}

pub fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_blocked_v4(mapped);
            }
            let seg0 = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (seg0 & 0xfe00) == 0xfc00 // unique local fc00::/7
                || (seg0 & 0xffc0) == 0xfe80 // link-local fe80::/10
        }
    }
}

pub fn is_blocked_host(host: &str) -> bool {
    let h = host
        .trim()
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    if let Ok(ip) = h.parse::<IpAddr>() {
        return is_blocked_ip(ip);
    }
    h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".internal")
}

/// Validate an absolute outbound URL before sending a request.
pub fn validate_outbound_url(raw: &str) -> Result<(), String> {
    if allow_private_networks() {
        return Ok(());
    }
    let url = reqwest::Url::parse(raw).map_err(|e| format!("Invalid URL: {}", e))?;
    match url.scheme() {
        "http" | "https" => {}
        other => return Err(format!("Unsupported URL scheme '{}'. Only http/https are allowed.", other)),
    }
    let host = url.host_str().ok_or_else(|| "URL has no host.".to_string())?;
    if is_blocked_host(host) {
        return Err(format!(
            "Blocked outbound request to private/loopback host '{}'. Set HTTP_ALLOW_PRIVATE_NETWORKS=true to allow internal targets.",
            host
        ));
    }
    Ok(())
}

/// DNS resolver that drops private/loopback results (also protects against DNS rebinding and
/// redirects to hostnames that resolve to internal addresses).
pub struct SsrfSafeResolver;

impl reqwest::dns::Resolve for SsrfSafeResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let host = name.as_str().to_string();
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();

            // The configured app host is used for internal relative self-calls.
            let is_app_host = host.eq_ignore_ascii_case(&Env::get_or("APP_HOST", "127.0.0.1"));
            let allow = allow_private_networks() || is_app_host;
            let safe: Vec<SocketAddr> = addrs
                .into_iter()
                .filter(|a| allow || !is_blocked_ip(a.ip()))
                .collect();
            if safe.is_empty() {
                return Err(Box::<dyn std::error::Error + Send + Sync>::from(format!(
                    "Blocked outbound request: '{}' resolves to a private/loopback address.",
                    host
                )));
            }
            Ok(Box::new(safe.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

pub fn resolver() -> Arc<SsrfSafeResolver> {
    Arc::new(SsrfSafeResolver)
}

/// Redirect policy: max 3 hops and never redirect to a private/loopback literal host
/// (same-origin redirects are always followed).
pub fn redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 3 {
            return attempt.error("too many redirects");
        }
        let same_origin = attempt
            .previous()
            .last()
            .map(|p| {
                p.host_str() == attempt.url().host_str()
                    && p.port_or_known_default() == attempt.url().port_or_known_default()
            })
            .unwrap_or(false);
        let safe_target = attempt
            .url()
            .host_str()
            .map(|h| !is_blocked_host(h))
            .unwrap_or(false);
        if same_origin || allow_private_networks() || safe_target {
            attempt.follow()
        } else {
            attempt.error("redirect to a private/loopback address is blocked")
        }
    })
}
