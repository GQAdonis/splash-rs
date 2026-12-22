//! Restrict the unauthenticated API to explicit loopback hosts and native clients.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::{HOST, ORIGIN};
use axum::http::{StatusCode, Version};
use axum::middleware::Next;
use axum::response::Response;

use crate::error::ApiError;

const LOOPBACK: [&str; 3] = ["127.0.0.1", "localhost", "[::1]"];

/// The published loopback IP and optional loopback names, without ports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllowedHosts(Arc<[String]>);

impl Default for AllowedHosts {
    fn default() -> Self {
        Self(LOOPBACK.map(str::to_owned).into())
    }
}

impl AllowedHosts {
    /// Accept only entries from the default loopback list. The server never
    /// resolves DNS or accepts a public name supplied through configuration.
    #[must_use]
    pub fn from_names(mut names: Vec<String>) -> Option<Self> {
        if !names.iter().any(|name| name == "127.0.0.1") {
            return None;
        }
        for name in &mut names {
            name.make_ascii_lowercase();
            if !LOOPBACK.contains(&name.as_str()) {
                return None;
            }
        }
        Some(Self(names.into()))
    }

    /// Resolved names for the operator's effective configuration.
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.0
    }

    fn accepts(&self, authority: &str) -> bool {
        self.0.iter().any(|host| {
            let Some((name, suffix)) = authority.split_at_checked(host.len()) else {
                return false;
            };
            name.eq_ignore_ascii_case(host)
                && (suffix.is_empty()
                    || suffix.strip_prefix(':').is_some_and(|port| {
                        port.bytes().all(|byte| byte.is_ascii_digit())
                            && port.parse::<u16>().is_ok()
                    }))
        })
    }
}

fn request_authority(request: &Request) -> Option<&str> {
    let target = request.uri().authority().map(|authority| authority.as_str());
    let mut hosts = request.headers().get_all(HOST).iter();
    match (hosts.next(), hosts.next()) {
        (Some(value), None) => {
            let host = value.to_str().ok()?;
            // An absolute request target must agree with the Host field.
            target
                .is_none_or(|name| name.eq_ignore_ascii_case(host))
                .then_some(host)
        }
        (None, None) if request.version() == Version::HTTP_2 => target,
        _ => None,
    }
}

pub(crate) async fn require_loopback(
    State(allowed): State<AllowedHosts>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if request.headers().contains_key(ORIGIN)
        || !request_authority(&request).is_some_and(|host| allowed.accepts(host))
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "a loopback host and no Origin header are required",
        ));
    }
    Ok(next.run(request).await)
}
