//! Who may talk to the daemon. It listens on this computer only, but every web page in the browser also runs on this computer.
//!
//! 1. `Host` must be this address: a foreign name that was pointed at 127.0.0.1 (DNS rebinding) is refused.
//! 2. `Origin`, which browsers add and pages cannot change, must be this address or missing.
//! 3. Everything under `/v1` needs the token, which only the owner of the computer can read.
//!
//! There are no CORS headers at all, so a foreign page could not read an answer either.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse as _, Response};

use super::http::{App, refuse};

/// Name of the WebSocket protocol. The token travels as a second one, because a page cannot set headers there.
pub const WS_PROTOCOL: &str = "buho.v1";
const WS_TOKEN: &str = "token.";

pub async fn check(State(app): State<App>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    if !is_here(text(headers, header::HOST), app.port) {
        return refuse(StatusCode::FORBIDDEN, "wrong Host header");
    }
    let origin_ok = match headers.get(header::ORIGIN) {
        None => true,
        Some(o) => o.to_str().ok().and_then(|o| o.strip_prefix("http://")).is_some_and(|o| is_here(o, app.port)),
    };
    if !origin_ok {
        return refuse(StatusCode::FORBIDDEN, "requests from other web pages are refused");
    }
    if request.uri().path().starts_with("/v1/") && !token(headers).is_some_and(|t| same(t, &app.token)) {
        return refuse(StatusCode::UNAUTHORIZED, "token missing or wrong; it is in ~/.config/buho/token");
    }
    let mut response = next.run(request).await.into_response();
    let set = [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::CACHE_CONTROL, "no-store"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'self'; connect-src 'self' ws://127.0.0.1:* ws://localhost:*; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
        ),
    ];
    for (name, value) in set {
        response.headers_mut().insert(name, header::HeaderValue::from_static(value));
    }
    response
}

fn text(headers: &HeaderMap, name: header::HeaderName) -> &str {
    headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or("")
}

fn is_here(host: &str, port: u16) -> bool {
    host.rsplit_once(':').is_some_and(|(name, p)| matches!(name, "127.0.0.1" | "localhost") && p == port.to_string())
}

fn token(headers: &HeaderMap) -> Option<&str> {
    let bearer = text(headers, header::AUTHORIZATION).strip_prefix("Bearer ");
    bearer.or_else(|| {
        text(headers, header::SEC_WEBSOCKET_PROTOCOL).split(',').find_map(|p| p.trim().strip_prefix(WS_TOKEN))
    })
}

/// Compares without telling by its time where the first difference is.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        assert!(is_here("127.0.0.1:47174", 47174) && is_here("localhost:47174", 47174));
        for bad in [
            "",
            "127.0.0.1",
            "127.0.0.1:80",
            "evil.example:47174",
            "127.0.0.1.evil.example:47174",
            "localhost:47174@evil",
        ] {
            assert!(!is_here(bad, 47174), "{bad}");
        }
    }

    #[test]
    fn tokens() {
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab") && !same("", "abc"));
    }
}
