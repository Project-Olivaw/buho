//! The files of the simulator page. They are part of the program, so the page works offline and from any folder.

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse as _, Response};

use super::http::refuse;

include!(concat!(env!("OUT_DIR"), "/web_files.rs"));

pub fn has(name: &str) -> bool {
    FILES.iter().any(|(n, _)| *n == name)
}

pub fn file(name: &str) -> Response {
    let Some((_, bytes)) = FILES.iter().find(|(n, _)| *n == name) else {
        return refuse(StatusCode::NOT_FOUND, "no such page");
    };
    let kind = match name.rsplit_once('.').map_or("", |(_, e)| e) {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "json" => "application/json",
        _ => "application/octet-stream",
    };
    ([(header::CONTENT_TYPE, kind)], *bytes).into_response()
}
