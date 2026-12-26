//! `buho hook claude`: turns the hooks of Claude Code into states.
//!
//! Claude Code runs a command at certain moments and writes a JSON object to its input. Of that object only five fields are read: which session,
//! which moment, which kind of notification, which tool, which kind of error. The prompt, the messages, the tool's input and the transcript are in
//! there too, and are skipped by the parser without being kept.
//!
//! Rules: never print, never fail, never wait. A hook must not change what Claude does.

mod install;

use std::io::{BufReader, stdin};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::client;
use crate::run::slug;

pub use install::{install, printed, uninstall};

/// The whole hook ends after this time, whatever happens.
const LIMIT: Duration = Duration::from_millis(400);

/// The only fields that are read. Do not add `prompt`, `message`, `tool_input` or `last_assistant_message`: see "Privacy" in `docs/spec.md`.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Input {
    session_id: String,
    hook_event_name: String,
    notification_type: String,
    tool_name: String,
    error: String,
}

/// Moments Claude Code is asked to tell us, with the matcher where one is needed. The names were checked against
/// <https://code.claude.com/docs/en/hooks.md> on 2026-12-25.
pub const EVENTS: &[(&str, Option<&str>)] = &[
    ("SessionStart", None),
    ("UserPromptSubmit", None),
    ("PreToolUse", Some("AskUserQuestion|ExitPlanMode")),
    ("PermissionRequest", None),
    ("PostToolUse", None),
    ("PostToolUseFailure", None),
    (
        "Notification",
        Some("elicitation_dialog|elicitation_url_dialog|elicitation_complete|elicitation_response|agent_needs_input"),
    ),
    ("Stop", None),
    ("StopFailure", None),
    ("Interrupt", None),
    ("SessionEnd", None),
];

/// Reads the hook's input and reports. Always ends well.
pub fn hook() {
    std::thread::spawn(|| {
        std::thread::sleep(LIMIT);
        std::process::exit(0);
    });
    let Ok(input) = serde_json::from_reader::<_, Input>(BufReader::new(stdin().lock())) else { return };
    let commands = commands(&input);
    if !commands.is_empty() {
        client::polite(&Value::Array(commands));
    }
}

/// What a moment means for the robot.
///
/// The session is `claude/1a2b3c4d`. A question of that session has a name of its own below it, `claude/1a2b3c4d/bash`, so that a second tool that
/// ends at the same time does not answer the question for you.
fn commands(input: &Input) -> Vec<Value> {
    let session: String = input.session_id.chars().filter(char::is_ascii_alphanumeric).take(8).collect();
    if session.is_empty() {
        return vec![];
    }
    let session = format!("claude/{}", session.to_ascii_lowercase());
    let state = |state: &str| json!({"do": "state", "state": state, "source": session});
    let clear = json!({"do": "clear", "source": format!("{session}/")});
    let ask = |what: &str| format!("{session}/{}", if what.is_empty() { "question" } else { what });
    let asks = |what: &str| json!({"do": "state", "state": "needs_you", "source": ask(what), "icon": "question"});
    let answered = |what: &str| json!({"do": "state", "state": "idle", "source": ask(what)});
    let tool = slug(&input.tool_name);
    match input.hook_event_name.as_str() {
        "UserPromptSubmit" => vec![clear, state("working")],
        "PreToolUse" if matches!(input.tool_name.as_str(), "AskUserQuestion" | "ExitPlanMode") => vec![asks(&tool)],
        "PermissionRequest" => vec![asks(&tool)],
        // A single tool that failed is normal work, not a failure.
        "PostToolUse" | "PostToolUseFailure" => vec![answered(&tool), state("working")],
        "Notification" => match input.notification_type.as_str() {
            "elicitation_dialog" | "elicitation_url_dialog" => vec![asks("form")],
            "elicitation_complete" | "elicitation_response" => vec![answered("form")],
            "agent_needs_input" => vec![asks("agent")],
            _ => vec![],
        },
        "Stop" => vec![clear, state("done")],
        "StopFailure" => {
            let icon = if input.error == "rate_limit" { "clock" } else { "cross" };
            let mut failed = state("failed");
            failed["icon"] = icon.into();
            vec![clear, failed]
        }
        "Interrupt" | "SessionStart" | "SessionEnd" => vec![clear],
        _ => vec![],
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn said(event: &str, more: &Value) -> Vec<Value> {
        let mut v = json!({"session_id": "1A2B3C4D-0000-4000-8000-000000000000", "hook_event_name": event, "cwd": "/secret/place",
            "prompt": "secret prompt", "message": "secret message", "tool_input": {"command": "secret command"},
            "last_assistant_message": "secret answer", "transcript_path": "/secret/transcript"});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        commands(&serde_json::from_value(v).unwrap())
    }

    #[test]
    fn every_moment_makes_valid_commands_without_any_content() {
        for (event, _) in EVENTS {
            for more in [
                json!({"tool_name": "AskUserQuestion"}),
                json!({"tool_name": "mcp__some_server__do_things"}),
                json!({"error": "rate_limit"}),
                json!({"notification_type": "elicitation_dialog"}),
            ] {
                for c in said(event, &more) {
                    let line = c.to_string();
                    buho_proto::decode(line.as_bytes()).unwrap_or_else(|e| panic!("{line}: {e}"));
                    assert!(!line.contains("secret"), "{line}");
                }
            }
        }
    }

    #[test]
    fn the_plugin_asks_for_the_same_moments() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../integrations/claude-code/plugin/hooks/hooks.json");
        let plugin: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let hooks = plugin["hooks"].as_object().unwrap();
        assert_eq!(hooks.len(), EVENTS.len());
        for (event, matcher) in EVENTS {
            let entry = &hooks[*event][0];
            assert_eq!(entry["matcher"].as_str(), *matcher, "{event}");
            let hook = &entry["hooks"][0];
            assert_eq!((&hook["async"], hook["command"].as_str().unwrap().ends_with("; exit 0")), (&json!(true), true));
        }
    }

    #[test]
    fn a_permission_and_its_answer_have_the_same_name() {
        let bash = json!({"tool_name": "Bash"});
        assert_eq!(said("PermissionRequest", &bash)[0]["source"], "claude/1a2b3c4d/bash");
        let after = said("PostToolUse", &bash);
        assert_eq!((&after[0]["state"], &after[0]["source"]), (&json!("idle"), &json!("claude/1a2b3c4d/bash")));
        let other = said("PostToolUse", &json!({"tool_name": "Read"}));
        assert_ne!(other[0]["source"], "claude/1a2b3c4d/bash");
    }

    #[test]
    fn a_failed_tool_is_not_a_failure_and_an_unknown_moment_is_nothing() {
        assert!(said("PostToolUseFailure", &json!({"tool_name": "Bash"})).iter().all(|c| c["state"] != "failed"));
        assert!(said("PreToolUse", &json!({"tool_name": "Bash"})).is_empty());
        assert!(said("SomethingNew", &json!({})).is_empty());
        assert!(commands(&Input::default()).is_empty());
    }
}
