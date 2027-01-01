//! From a program to the head of the simulated robot, over the real daemon. And everything that must not work.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::needless_pass_by_value)]

use std::fs;
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BUHO: &str = env!("CARGO_BIN_EXE_buho");

/// A folder and a port of its own, and a daemon with a simulated robot if wanted. Everything is gone at the end.
struct Desk {
    home: PathBuf,
    port: u16,
    daemon: Option<Child>,
}

impl Desk {
    fn empty() -> Self {
        static N: AtomicU16 = AtomicU16::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("buho-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        // A port that is free now.
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        Self { home, port, daemon: None }
    }

    /// The port was free a moment ago. Another test or another program can take it before the daemon does: then a new desk, with a new port.
    fn with_robot() -> Self {
        for _ in 0..3 {
            let mut d = Self::empty();
            d.daemon =
                Some(d.command(&["sim", "--no-open"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
            let end = Instant::now() + Duration::from_secs(6);
            while Instant::now() < end {
                if d.status()["report"].is_object() {
                    return d;
                }
                std::thread::sleep(Duration::from_millis(40));
            }
        }
        panic!("the simulated robot did not start, three times in a row");
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(BUHO);
        c.args(args)
            .env("HOME", &self.home)
            .env("BUHO_HOME", self.home.join("buho"))
            .env("BUHO_PORT", self.port.to_string());
        c.env_remove("CLAUDE_CONFIG_DIR");
        c
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn hook(&self, input: &Value) -> Output {
        let mut c = self
            .command(&["hook", "claude"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
        c.wait_with_output().unwrap()
    }

    fn token(&self) -> String {
        fs::read_to_string(self.home.join("buho/token")).unwrap().trim().to_owned()
    }

    fn status(&self) -> Value {
        serde_json::from_slice(&self.run(&["status", "--json"]).stdout).unwrap_or(Value::Null)
    }

    /// Waits until the status is as expected.
    fn wait(&self, what: &str, ok: impl Fn(&Value) -> bool) -> Value {
        let end = Instant::now() + Duration::from_secs(12);
        loop {
            let s = self.status();
            if ok(&s) {
                return s;
            }
            assert!(Instant::now() < end, "{what} did not happen: {s:#}");
            std::thread::sleep(Duration::from_millis(40));
        }
    }

    fn wait_shows(&self, state: &str) -> Value {
        self.wait(state, |s| s["report"]["state"] == state)
    }

    /// A request with exactly these headers. Returns the whole answer.
    fn raw(&self, first: &str, headers: &[String], body: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        s.set_read_timeout(Some(Duration::from_millis(700))).unwrap();
        let headers = headers.join("\r\n");
        write!(s, "{first} HTTP/1.1\r\n{headers}\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        let mut out = vec![];
        let _ = s.read_to_end(&mut out);
        String::from_utf8_lossy(&out).into_owned()
    }

    fn here(&self) -> String {
        format!("Host: 127.0.0.1:{}", self.port)
    }

    fn bearer(&self) -> String {
        format!("Authorization: Bearer {}", self.token())
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        if let Some(d) = &mut self.daemon {
            let _ = d.kill();
            let _ = d.wait();
        }
        let _ = fs::remove_dir_all(&self.home);
    }
}

fn claude(session: &str, event: &str, more: Value) -> Value {
    let mut v = json!({"session_id": session, "hook_event_name": event, "cwd": "/private/place", "prompt": "SECRET", "message": "SECRET",
        "tool_input": {"command": "SECRET"}, "last_assistant_message": "SECRET"});
    v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    v
}

#[test]
fn a_question_from_claude_moves_the_head_until_it_is_answered() {
    let d = Desk::with_robot();
    let (a, b) = ("aaaaaaaa-1111", "bbbbbbbb-2222");
    let out = d.hook(&claude(a, "UserPromptSubmit", json!({})));
    assert!(out.status.success() && out.stdout.is_empty() && out.stderr.is_empty(), "a hook is silent");
    d.wait_shows("working");
    d.hook(&claude(a, "PermissionRequest", json!({"tool_name": "Bash"})));
    let s = d.wait_shows("needs_you");
    assert_eq!(s["report"]["source"], "claude/aaaaaaaa/bash");
    // The head really moves: up, to look at you.
    d.wait("looking up", |s| s["report"]["pitch"].as_f64().is_some_and(|p| p > 8.0));
    // Another session that finishes, and another tool that ends, answer nothing.
    d.hook(&claude(b, "Stop", json!({})));
    d.hook(&claude(a, "PostToolUse", json!({"tool_name": "Read"})));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(d.status()["report"]["waiting"], 1);
    d.hook(&claude(a, "PostToolUse", json!({"tool_name": "Bash"})));
    d.wait("the answer", |s| s["report"]["waiting"] == 0);
    d.hook(&claude(a, "Stop", json!({})));
    d.wait_shows("done");
    d.wait_shows("idle");
    let everything = d.status().to_string();
    assert!(!everything.contains("SECRET") && !everything.contains("private"));
}

#[test]
fn a_pat_on_the_head_means_seen() {
    let d = Desk::with_robot();
    d.run(&["state", "needs_you", "--source", "deploy"]);
    d.wait_shows("needs_you");
    let touch = |down: bool| {
        let first = "POST /v1/sim/touch";
        d.raw(
            first,
            &[d.here(), d.bearer(), "Content-Type: application/json".into(), "Connection: close".into()],
            &json!({"down": down}).to_string(),
        )
    };
    assert!(touch(true).contains("200 OK"));
    std::thread::sleep(Duration::from_millis(200));
    touch(false);
    let s = d.wait("seen", |s| s["states"][0]["seen"] == true);
    assert_eq!(s["report"]["waiting"], 1, "seen is not answered");
    d.wait_shows("idle");
}

#[test]
fn run_shows_the_command_and_keeps_its_exit_code() {
    let d = Desk::with_robot();
    let mut long = d.command(&["run", "--source", "run/test", "--", "sh", "-c", "sleep 1.2; echo out; exit 7"]);
    let child = long.stdout(Stdio::piped()).spawn().unwrap();
    d.wait_shows("working");
    let out = child.wait_with_output().unwrap();
    assert_eq!((out.status.code(), out.stdout.as_slice()), (Some(7), b"out\n".as_slice()));
    d.wait_shows("failed");
    assert_eq!(d.run(&["run", "--", "true"]).status.code(), Some(0));
}

#[test]
fn a_foreign_web_page_is_refused() {
    let d = Desk::with_robot();
    let body = r#"{"do":"move","move":"shake"}"#;
    let ask = |headers: &[String]| d.raw("POST /v1/do", &[headers, &["Connection: close".into()]].concat(), body);
    let ok = ask(&[d.here(), d.bearer()]);
    assert!(ok.starts_with("HTTP/1.1 200"), "{ok}");
    assert!(!ok.to_lowercase().contains("access-control-allow"), "no page may read an answer");

    let evil = "Origin: https://evil.example".to_owned();
    for (what, headers, code) in [
        ("another origin, even with the token", vec![d.here(), d.bearer(), evil.clone()], 403),
        ("a page from a file", vec![d.here(), d.bearer(), "Origin: null".into()], 403),
        ("another port on this computer", vec![d.here(), d.bearer(), "Origin: http://127.0.0.1:3000".into()], 403),
        ("a foreign name for 127.0.0.1", vec![format!("Host: evil.example:{}", d.port), d.bearer()], 403),
        ("no token", vec![d.here()], 401),
        ("a wrong token", vec![d.here(), format!("Authorization: Bearer {}", "0".repeat(64))], 401),
    ] {
        let answer = ask(&headers);
        assert!(answer.starts_with(&format!("HTTP/1.1 {code}")), "{what}: {answer}");
    }
    // The question a browser asks before it sends JSON or a token to another origin.
    let preflight = d.raw(
        "OPTIONS /v1/do",
        &[d.here(), evil.clone(), "Access-Control-Request-Method: POST".into(), "Connection: close".into()],
        "",
    );
    assert!(preflight.starts_with("HTTP/1.1 403"), "{preflight}");
    // WebSockets have no such question, so the check has to be ours.
    let up = |more: &[String]| {
        let base = [
            d.here(),
            "Connection: Upgrade".into(),
            "Upgrade: websocket".into(),
            "Sec-WebSocket-Version: 13".into(),
            "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==".into(),
        ];
        d.raw("GET /v1/ws", &[&base, more].concat(), "")
    };
    let token = format!("Sec-WebSocket-Protocol: buho.v1, token.{}", d.token());
    assert!(up(std::slice::from_ref(&token)).starts_with("HTTP/1.1 101"));
    assert!(up(&[token, evil]).starts_with("HTTP/1.1 403"));
    assert!(up(&["Sec-WebSocket-Protocol: buho.v1".into()]).starts_with("HTTP/1.1 401"));
}

#[test]
#[cfg(unix)]
fn only_the_owner_can_read_the_token() {
    use std::os::unix::fs::PermissionsExt as _;
    let d = Desk::with_robot();
    let mode = |p: &str| fs::metadata(d.home.join(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode("buho"), mode("buho/token")), (0o700, 0o600));
}

#[test]
fn wrong_commands_get_an_answer_that_helps() {
    let d = Desk::with_robot();
    let ask = |body: &str| d.raw("POST /v1/do", &[d.here(), d.bearer(), "Connection: close".into()], body);
    for (body, about) in [
        (r#"{"do":"state","state":"message","source":"Re: Your invoice"}"#, r#""about":"source""#),
        (r#"{"do":"dance"}"#, r#""code":"unknown_command""#),
        ("not json", r#""code":"bad_json""#),
        (r#"[{"do":"move","move":"nod"},{"do":"move","move":"moonwalk"}]"#, r#""about":"move""#),
    ] {
        let answer = ask(body);
        assert!(answer.starts_with("HTTP/1.1 400") && answer.contains(about), "{body}: {answer}");
    }
    assert!(ask(&"x".repeat(20_000)).starts_with("HTTP/1.1 413"));
    assert!(ask(r#"{"do":"look","yaw":120}"#).contains(r#""limited":true"#));
}

/// The rule of the spec: under 100 ms, silent, successful. Measured with the start of the program.
#[test]
fn without_a_daemon_nobody_waits() {
    let d = Desk::empty();
    let quick = |what: &str, f: &dyn Fn() -> Output| {
        // The best of five: the computer may be busy with something else.
        let best = (0..5).map(|_| {
            let start = Instant::now();
            let out = f();
            assert!(out.status.success() && out.stdout.is_empty() && out.stderr.is_empty(), "{what}: {out:?}");
            start.elapsed()
        });
        let best = best.min().unwrap();
        println!("{what}: {best:?}");
        assert!(best < Duration::from_millis(100), "{what} took {best:?}");
    };
    let state = || d.run(&["state", "done", "--source", "x"]);
    let hook = || d.hook(&claude("aaaaaaaa", "Stop", json!({})));
    quick("state, never used before", &state);
    fs::create_dir_all(d.home.join("buho")).unwrap();
    fs::write(d.home.join("buho/token"), "0".repeat(64)).unwrap();
    quick("state, no daemon", &state);
    quick("hook, no daemon", &hook);
    let _silent = TcpListener::bind(("127.0.0.1", d.port)).unwrap();
    quick("state, a daemon that hangs", &state);
    quick("hook, a daemon that hangs", &hook);
    assert_eq!(d.run(&["move", "nod"]).status.code(), Some(3), "a person gets an error");
}

#[test]
fn settings_are_kept_and_checked() {
    let d = Desk::with_robot();
    assert!(d.run(&["set", "--mute", "off", "--quiet-hours", "22:00-07:30", "--bright", "40"]).status.success());
    assert!(!d.run(&["set", "--quiet-hours", "late"]).status.success());
    assert!(!d.run(&["set", "--bright", "0"]).status.success());
    d.wait("sound on", |s| s["report"]["mute"] == false || s["settings"]["mute"] == false);
    let text = fs::read_to_string(d.home.join("buho/settings.toml")).unwrap();
    assert!(text.contains("mute = false") && text.contains("22:00-07:30") && text.contains("bright = 40"), "{text}");
}

#[test]
fn installing_the_hooks_changes_nothing_else() {
    let d = Desk::empty();
    let path = d.home.join(".claude/settings.json");
    let read = || -> Value { serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap() };
    // Nothing there yet.
    assert!(d.run(&["install", "claude"]).status.success());
    assert_eq!(read()["hooks"]["Stop"].as_array().unwrap().len(), 1);
    assert!(d.run(&["uninstall", "claude"]).status.success());
    assert_eq!(read(), json!({}));
    // Somebody's own settings, with own hooks on the same event.
    let own = json!({"model": "opus", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "say done"}]}]}, "permissions": {"allow": ["Bash(ls)"]}});
    fs::write(&path, own.to_string()).unwrap();
    for _ in 0..2 {
        assert!(d.run(&["install", "claude"]).status.success());
    }
    let new = read();
    assert_eq!((&new["model"], &new["permissions"]), (&own["model"], &own["permissions"]));
    let stop = new["hooks"]["Stop"].as_array().unwrap();
    assert_eq!((stop.len(), &stop[0]), (2, &own["hooks"]["Stop"][0]), "twice is the same as once");
    let ours = &stop[1]["hooks"][0];
    assert_eq!((&ours["type"], &ours["async"]), (&json!("command"), &json!(true)));
    // The command as a shell runs it, without a daemon: silent and successful.
    let mut shell = Command::new("sh")
        .arg("-c")
        .arg(ours["command"].as_str().unwrap())
        .env("HOME", &d.home)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(shell.status.success() && shell.stdout.is_empty());
    shell.stderr.clear();
    assert!(d.run(&["uninstall", "claude"]).status.success());
    assert_eq!(read(), own);
    // A broken file is not touched.
    fs::write(&path, "{ not json").unwrap();
    assert!(!d.run(&["install", "claude"]).status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ not json");
}
