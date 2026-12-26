//! Talks to the daemon. Only the standard library and a hard time limit: this runs inside other people's work.

use std::io::{BufRead as _, BufReader, ErrorKind, Read as _, Write as _};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use serde_json::Value;

use crate::home;

/// Limit for a program that must not wait: the robot is a nice extra, never a reason to be slow.
pub const POLITE: Duration = Duration::from_millis(80);
/// Limit for a person at the keyboard.
pub const PATIENT: Duration = Duration::from_secs(3);

/// One request. The answer is the status and the JSON body.
pub fn request(method: &str, path: &str, body: Option<&Value>, limit: Duration) -> Result<(u16, Value)> {
    let end = Instant::now() + limit;
    let mut reader = open(method, path, body, limit)?;
    let left = |stream: &TcpStream| -> Result<()> {
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).context("no answer in time")?;
        Ok(stream.set_read_timeout(Some(left))?)
    };
    left(reader.get_ref())?;
    let (status, length) = head(&mut reader)?;
    let mut raw = vec![0; length.min(1 << 20)];
    left(reader.get_ref())?;
    reader.read_exact(&mut raw)?;
    Ok((status, serde_json::from_slice(&raw).unwrap_or(Value::Null)))
}

/// Every line of an endless answer, until `each` returns false or the daemon goes away.
pub fn stream(path: &str, mut each: impl FnMut(&str) -> bool) -> Result<()> {
    let mut reader = open("GET", path, None, PATIENT)?;
    reader.get_ref().set_read_timeout(None)?;
    let (status, _) = head(&mut reader)?;
    if status != 200 {
        bail!("the daemon answered {status}");
    }
    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        // Chunk sizes of HTTP stand on lines of their own; the messages all start with a brace.
        if line.starts_with('{') && !each(line.trim_end()) {
            break;
        }
        line.clear();
    }
    Ok(())
}

fn open(method: &str, path: &str, body: Option<&Value>, limit: Duration) -> Result<BufReader<TcpStream>> {
    let token = home::token().context("no daemon has run here yet: buho sim")?;
    let port = home::port();
    let mut stream =
        TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), limit).map_err(|e| {
            if e.kind() == ErrorKind::ConnectionRefused {
                anyhow::anyhow!("no daemon: start `buho daemon` or `buho sim`")
            } else {
                e.into()
            }
        })?;
    stream.set_write_timeout(Some(limit))?;
    stream.set_nodelay(true)?;
    let body = body.map(Value::to_string).unwrap_or_default();
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes())?;
    Ok(BufReader::new(stream))
}

/// Status and length of the body.
fn head(reader: &mut BufReader<TcpStream>) -> Result<(u16, usize)> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let status = line.split(' ').nth(1).and_then(|s| s.parse().ok()).context("that is not the daemon")?;
    let mut length = 0;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" {
            return Ok((status, length));
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap_or(0);
        }
    }
}

/// Sends a command for a program that must not wait or fail: no daemon, no robot, no problem.
pub fn polite(command: &Value) {
    let _ = request("POST", "/v1/do", Some(command), POLITE);
}

/// Sends a command for a person, who wants to know why nothing moves.
pub fn patient(path: &str, body: &Value) -> Result<Value> {
    let (status, answer) = request("POST", path, Some(body), PATIENT)?;
    if status == 200 {
        return Ok(answer);
    }
    bail!("{}", answer["error"].as_str().map_or_else(|| format!("the daemon answered {status}"), str::to_owned))
}
