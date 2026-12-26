//! `buho daemon` and `buho sim`: owns the robot, listens on 127.0.0.1.

mod guard;
mod http;
mod hub;
mod link;
mod quiet;
mod sim;
mod web;

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result};
use tokio::net::TcpListener;

use crate::home;
use http::App;
use hub::Hub;
use sim::Sim;

/// More often than the robot's patience of `[motion] host_timeout_s`.
const BEAT: Duration = Duration::from_secs(4);

/// Which robot.
pub enum Robot {
    /// On USB, found by its name, or on the port that was named.
    Usb(Option<String>),
    /// On the web page.
    Simulated {
        /// Open the page in the browser.
        open: bool,
    },
}

/// Runs until Ctrl-C.
#[tokio::main(flavor = "current_thread")]
pub async fn run(robot: Robot) -> Result<()> {
    let token = home::token_or_new()?;
    let settings = home::settings()?;
    let port = home::port();
    let quiet_now = quiet::is_now(&settings.quiet_hours)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .with_context(|| format!("port {port} is taken; is another daemon running? BUHO_PORT changes the port"))?;
    let hub = Arc::new(Hub::new(settings));
    hub.set_quiet(quiet_now);
    let mut simulated = None;
    let for_link = hub.clone();
    match robot {
        Robot::Usb(name) => {
            std::thread::Builder::new().name("usb".into()).spawn(move || link::serial(&for_link, name.as_deref()))?;
            println!("buho: listening on 127.0.0.1:{port}");
        }
        Robot::Simulated { open } => {
            let sim = Arc::new(Sim::new());
            simulated = Some(sim.clone());
            std::thread::Builder::new().name("sim".into()).spawn(move || sim.run(&for_link))?;
            // Behind the `#`, so the browser never sends the token anywhere.
            let page = format!("http://127.0.0.1:{port}/#{token}");
            println!("buho: simulated robot on\n  {page}\nStop it with Ctrl-C.");
            if open {
                open_page(&page);
            }
        }
    }
    let clock = hub.clone();
    tokio::spawn(async move {
        let mut beat = tokio::time::interval(BEAT);
        loop {
            beat.tick().await;
            clock.beat();
            if let Ok(q) = quiet::is_now(&clock.settings().quiet_hours) {
                clock.set_quiet(q);
            }
        }
    });
    let app = App { hub, sim: simulated, token: token.into(), port };
    tokio::select! {
        end = axum::serve(listener, http::router(app)) => end?,
        _ = tokio::signal::ctrl_c() => {}
        () = terminated() => {}
    }
    Ok(())
}

#[cfg(unix)]
async fn terminated() {
    use tokio::signal::unix::{SignalKind, signal};
    match signal(SignalKind::terminate()) {
        Ok(mut s) => {
            s.recv().await;
        }
        Err(_) => std::future::pending().await,
    }
}

#[cfg(not(unix))]
async fn terminated() {
    std::future::pending().await
}

fn open_page(page: &str) {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(program).arg(page).spawn();
}
