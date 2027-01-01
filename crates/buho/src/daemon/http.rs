//! The web server on 127.0.0.1. What it offers is described in `docs/software/api.md`.

use std::convert::Infallible;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse as _, Response};
use axum::routing::{get, post};
use axum::{Json, Router, middleware};
use buho_proto::decode;
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;
use tokio_stream::StreamExt as _;
use tokio_stream::wrappers::BroadcastStream;

use super::guard::{self, WS_PROTOCOL};
use super::hub::{Hub, Line};
use super::quiet;
use super::sim::{Show, Sim};
use super::web;

/// A request may carry a list of commands: a whole drawing is sixteen of them.
const BODY_MAX: usize = 16 * 1024;
const LIST_MAX: usize = 32;

#[derive(Clone)]
pub struct App {
    pub hub: Arc<Hub>,
    pub sim: Option<Arc<Sim>>,
    pub token: Arc<str>,
    pub port: u16,
}

pub fn router(app: App) -> Router {
    Router::new()
        .route("/", get(|| async { web::file("index.html") }))
        .route("/scene.json", get(|| async { Json(scene()) }))
        .route("/{*path}", get(|Path(path): Path<String>| async move { web::file(&path) }))
        .route("/v1/status", get(fresh_status))
        .route("/v1/do", post(command))
        .route("/v1/settings", post(settings))
        .route("/v1/events", get(events))
        .route("/v1/ws", get(ws))
        .route("/v1/sim/touch", post(touch))
        .route("/v1/sim/ws", get(sim_ws))
        .layer(DefaultBodyLimit::max(BODY_MAX))
        .layer(middleware::from_fn_with_state(app.clone(), guard::check))
        .with_state(app)
}

/// An answer that says what is wrong.
pub fn refuse(status: StatusCode, error: &str) -> Response {
    (status, Json(json!({ "ok": false, "error": error }))).into_response()
}

/// Sizes for the page, from `hardware/params.toml`.
fn scene() -> Value {
    use buho_params as p;
    let meshes = ["base", "neck", "head"].iter().all(|n| web::has(&format!("assets/{n}.stl")));
    json!({
        "axis_z": p::JOINTS_PITCH_AXIS_Z_MM, "eye_spacing": p::HEAD_EYE_SPACING_MM, "glass_x": p::SIM_GLASS_X_MM, "eye_z": p::SIM_EYE_Z_MM,
        "lit": [p::SIM_LIT_WIDTH_MM, p::SIM_LIT_HEIGHT_MM],
        "view": [p::SIM_VIEW_REACH_MM, p::SIM_VIEW_AIM_Z_MM],
        "yaw": [p::JOINTS_YAW_MIN_DEG, p::JOINTS_YAW_MAX_DEG], "pitch": [p::JOINTS_PITCH_MIN_DEG, p::JOINTS_PITCH_MAX_DEG],
        "meshes": meshes,
        "robot": p::ROBOT_NAME,
        "displays": p::DISPLAYS_COUNT,
        "faces": buho_core::FACES,
        "moves": buho_proto::MoveName::ALL.iter().map(|m| m.slug()).collect::<Vec<_>>(),
    })
}

async fn fresh_status(State(app): State<App>) -> Json<Value> {
    app.hub.refresh().await;
    Json(status(&app))
}

fn status(app: &App) -> Value {
    let mut status = app.hub.status();
    status["sim"] = app.sim.is_some().into();
    status
}

/// One command or a list. All of them are checked before the first one is sent.
fn run(hub: &Hub, body: &[u8]) -> Result<Value, (StatusCode, Value)> {
    let bad = |error: String, code: &str, about: &str| {
        (StatusCode::BAD_REQUEST, json!({ "ok": false, "error": error, "code": code, "about": about }))
    };
    let body: Value = serde_json::from_slice(body).map_err(|e| bad(format!("not JSON: {e}"), "bad_json", "line"))?;
    let list = match body {
        Value::Array(list) if list.len() <= LIST_MAX => list,
        Value::Array(_) => return Err(bad(format!("more than {LIST_MAX} commands"), "too_long", "line")),
        one => vec![one],
    };
    let mut commands = vec![];
    for one in list {
        let line = one.to_string();
        let (_, command) = decode(line.as_bytes()).map_err(|e| {
            let code = serde_json::to_value(e.code).unwrap_or_default();
            bad(e.to_string(), code.as_str().unwrap_or(""), e.about)
        })?;
        commands.push(command);
    }
    let (mut robot, mut limited) = (true, false);
    for command in &commands {
        let Ok((sent, outside)) = hub.command(command) else {
            let body = json!({ "ok": false, "error": "no robot is connected", "code": "not_there", "about": "robot" });
            return Err((StatusCode::SERVICE_UNAVAILABLE, body));
        };
        (robot, limited) = (robot && sent, limited || outside);
    }
    let mut answer = json!({ "ok": true, "robot": robot });
    if limited {
        answer["limited"] = true.into();
    }
    Ok(answer)
}

async fn command(State(app): State<App>, body: Bytes) -> Response {
    match run(&app.hub, &body) {
        Ok(answer) => Json(answer).into_response(),
        Err((status, answer)) => (status, Json(answer)).into_response(),
    }
}

/// Changes only the fields that are there.
async fn settings(State(app): State<App>, Json(change): Json<Value>) -> Response {
    let mut all = serde_json::to_value(app.hub.settings()).unwrap_or_default();
    let (Some(into), Some(from)) = (all.as_object_mut(), change.as_object()) else {
        return refuse(StatusCode::BAD_REQUEST, "not an object");
    };
    into.extend(from.clone());
    let new: crate::home::Settings = match serde_json::from_value(all) {
        Ok(s) => s,
        Err(e) => return refuse(StatusCode::BAD_REQUEST, &e.to_string()),
    };
    let quiet = match quiet::is_now(&new.quiet_hours) {
        Ok(q) => q,
        Err(e) => return refuse(StatusCode::BAD_REQUEST, &e.to_string()),
    };
    if !(1..=100).contains(&new.bright) {
        return refuse(StatusCode::BAD_REQUEST, "bright is 1 to 100");
    }
    match app.hub.set(new.clone(), quiet) {
        Ok(()) => Json(json!({ "ok": true, "settings": new })).into_response(),
        Err(e) => refuse(StatusCode::INTERNAL_SERVER_ERROR, &format!("{e:#}")),
    }
}

/// One JSON object per line, for ever: for `curl` and for languages without a WebSocket.
async fn events(State(app): State<App>) -> Response {
    let hello = first(&app);
    let live = BroadcastStream::new(app.hub.listen()).filter_map(Result::ok);
    let lines = tokio_stream::once(hello).chain(live).map(|l| Ok::<_, Infallible>(format!("{l}\n")));
    ([(header::CONTENT_TYPE, "application/x-ndjson")], Body::from_stream(lines)).into_response()
}

/// The first event of every listener: how things are now.
fn first(app: &App) -> Line {
    let mut status = status(app);
    status["ev"] = "status".into();
    status.to_string().into()
}

/// Commands in, events out.
async fn ws(State(app): State<App>, up: WebSocketUpgrade) -> Response {
    up.max_message_size(BODY_MAX).protocols([WS_PROTOCOL]).on_upgrade(move |mut socket| async move {
        let mut events = app.hub.listen();
        if socket.send(Message::text(&*first(&app))).await.is_err() {
            return;
        }
        loop {
            let out = tokio::select! {
                event = events.recv() => match event {
                    Ok(line) => line.to_string(),
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return,
                },
                message = socket.recv() => match message {
                    Some(Ok(Message::Text(text))) => answer(&app.hub, text.as_bytes()),
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                    Some(Ok(_)) => continue,
                },
            };
            if socket.send(Message::text(out)).await.is_err() {
                return;
            }
        }
    })
}

/// The answer on a WebSocket carries the `id` of the question.
fn answer(hub: &Hub, text: &[u8]) -> String {
    let id = serde_json::from_slice::<Value>(text).ok().and_then(|v| v.get("id").cloned());
    let mut answer = run(hub, text).unwrap_or_else(|(_, a)| a);
    answer["ev"] = "answer".into();
    if let Some(id) = id {
        answer["id"] = id;
    }
    answer.to_string()
}

/// The hand of the person at the page.
async fn touch(State(app): State<App>, Json(body): Json<Value>) -> Response {
    let Some(sim) = &app.sim else { return refuse(StatusCode::NOT_FOUND, "this is not the simulator") };
    sim.set_hand(body["down"].as_bool().unwrap_or(false));
    Json(json!({ "ok": true })).into_response()
}

/// Pictures and sounds of the simulated robot, only for the page.
async fn sim_ws(State(app): State<App>, up: WebSocketUpgrade) -> Response {
    let Some(sim) = app.sim else { return refuse(StatusCode::NOT_FOUND, "this is not the simulator") };
    up.protocols([WS_PROTOCOL]).on_upgrade(move |mut socket: WebSocket| async move {
        let mut show = sim.watch();
        loop {
            let message = tokio::select! {
                s = show.recv() => match s {
                    Ok(Show::Frame(bytes)) => Message::binary(bytes.to_vec()),
                    Ok(Show::Sound(line)) => Message::text(&*line),
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                },
                m = socket.recv() => match m {
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                    Some(Ok(_)) => continue,
                },
            };
            if socket.send(message).await.is_err() {
                return;
            }
        }
        let _ = socket.send(Message::Close(Some(CloseFrame { code: close_code::AWAY, reason: "".into() }))).await;
    })
}
