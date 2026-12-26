//! `buho run -- <command>`: shows working, then done or failed. The command does not notice.

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use serde_json::json;

use crate::client;

/// Makes a source out of any text: small letters, digits and `. _ -`.
pub fn slug(text: &str) -> String {
    let clean = text
        .chars()
        .map(|c| c.to_ascii_lowercase())
        .map(|c| if c.is_ascii_alphanumeric() || "._-".contains(c) { c } else { '-' });
    clean.take(20).collect::<String>().trim_matches('-').to_owned()
}

/// Runs the command with the same input and output and ends with its exit code.
#[tokio::main(flavor = "current_thread")]
pub async fn run(command: &[OsString], source: Option<String>, quick: Duration) -> Result<ExitCode> {
    let (program, args) = command.split_first().context("which command?")?;
    let name = Path::new(program).file_name().map(|n| slug(&n.to_string_lossy())).filter(|n| !n.is_empty());
    let source =
        source.unwrap_or_else(|| format!("run/{}-{}", name.unwrap_or_else(|| "job".into()), std::process::id()));
    let start = Instant::now();
    let mut child = tokio::process::Command::new(program)
        .args(args)
        .spawn()
        .with_context(|| format!("cannot start {}", program.to_string_lossy()))?;
    client::polite(&json!({"do": "state", "state": "working", "source": source}));
    let status = loop {
        tokio::select! {
            status = child.wait() => break status?,
            // Ctrl-C reaches the command by itself. Stay, to report how it ended.
            _ = tokio::signal::ctrl_c() => {}
        }
    };
    let stopped = status.code().is_none_or(|c| c == 130);
    // Stopped by hand, or over so fast that nobody looked away: nothing to tell.
    let state = match (stopped || start.elapsed() < quick, status.success()) {
        (true, _) => "idle",
        (false, true) => "done",
        (false, false) => "failed",
    };
    client::polite(&json!({"do": "state", "state": state, "source": source}));
    Ok(status.code().map_or(ExitCode::from(130), |c| ExitCode::from(c as u8)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_name_becomes_a_source() {
        for (from, to) in [("cargo", "cargo"), ("My Script.sh", "my-script.sh"), ("ñandú", "and"), ("---", "")] {
            assert_eq!(slug(from), to);
        }
        assert!(buho_proto::is_source_text(&format!("run/{}-{}", slug(&"x".repeat(99)), u32::MAX)));
    }
}
