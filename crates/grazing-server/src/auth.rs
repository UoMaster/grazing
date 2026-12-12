use axum::http::{HeaderMap, header};
use grazing_protocol as protocol;

pub fn public_path(path: &str) -> bool {
    matches!(path, "/" | protocol::INFO | protocol::HEALTH)
}

pub fn bearer(headers: &HeaderMap, token: &str) -> bool {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .is_some_and(|value| value == token)
}

pub fn origin_allowed(headers: &HeaderMap) -> bool {
    if headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        == Some("cross-site")
    {
        return false;
    }
    let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    else {
        return true;
    };
    let Ok(uri) = origin.parse::<axum::http::Uri>() else {
        return false;
    };
    matches!(
        uri.host(),
        Some("127.0.0.1" | "localhost" | "::1" | "tauri.localhost")
    )
}
