//! Writes the hooks into the settings of Claude Code, and takes them out again. Everything else in the file stays as it is.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use serde_json::{Map, Value, json};

use super::EVENTS;

/// How our own entries are recognised.
const MARK: &str = " hook claude";

fn entries(command: &str) -> Map<String, Value> {
    let entry = |matcher: Option<&str>| {
        let hooks = json!([{ "type": "command", "command": command, "async": true, "timeout": 5 }]);
        match matcher {
            Some(m) => json!([{ "matcher": m, "hooks": hooks }]),
            None => json!([{ "hooks": hooks }]),
        }
    };
    EVENTS.iter().map(|(event, matcher)| ((*event).to_owned(), entry(*matcher))).collect()
}

/// The command for a shell. `exit 0` whatever happens: exit code 2 would stop Claude.
fn shell(program: &str) -> String {
    format!("'{}'{MARK} 2>/dev/null; exit 0", program.replace('\'', r"'\''"))
}

fn this_program() -> Result<String> {
    Ok(std::env::current_exe().context("where am I?")?.to_string_lossy().into_owned())
}

/// The snippet for people who edit their settings themselves.
pub fn printed() -> Result<String> {
    Ok(serde_json::to_string_pretty(&json!({ "hooks": entries(&shell(&this_program()?)) }))?)
}

fn default_path() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir).join("settings.json"));
    }
    Ok(std::env::home_dir().context("no home folder")?.join(".claude/settings.json"))
}

/// Adds the hooks. Doing it twice is the same as doing it once.
pub fn install(path: Option<PathBuf>) -> Result<PathBuf> {
    let ours = entries(&shell(&this_program()?));
    change(path, move |settings| {
        remove_ours(settings);
        let hooks = settings.entry("hooks").or_insert_with(|| json!({}));
        let hooks = hooks.as_object_mut().context("`hooks` in the settings is not an object")?;
        for (event, entry) in ours {
            let list = hooks.entry(event).or_insert_with(|| json!([]));
            let list = list.as_array_mut().context("a hook in the settings is not a list")?;
            list.extend(entry.as_array().cloned().unwrap_or_default());
        }
        Ok(())
    })
}

/// Takes the hooks out.
pub fn uninstall(path: Option<PathBuf>) -> Result<PathBuf> {
    change(path, |settings| {
        remove_ours(settings);
        Ok(())
    })
}

fn is_ours(hook: &Value) -> bool {
    hook["command"].as_str().is_some_and(|c| c.contains(MARK) && c.contains("buho"))
}

fn remove_ours(settings: &mut Map<String, Value>) {
    let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    let mut touched = false;
    for list in hooks.values_mut().filter_map(Value::as_array_mut) {
        list.retain_mut(|group| {
            let Some(inner) = group.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
            let before = inner.len();
            inner.retain(|h| !is_ours(h));
            touched |= inner.len() != before;
            inner.len() == before || !inner.is_empty()
        });
    }
    if touched {
        hooks.retain(|_, list| list.as_array().is_none_or(|l| !l.is_empty()));
        if hooks.is_empty() {
            settings.shift_remove("hooks");
        }
    }
}

fn change(path: Option<PathBuf>, edit: impl FnOnce(&mut Map<String, Value>) -> Result<()>) -> Result<PathBuf> {
    let path = path.map_or_else(default_path, Ok)?;
    let old = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e).with_context(|| format!("{}", path.display())),
    };
    let mut settings = match old.as_deref().map(str::trim) {
        None | Some("") => Map::new(),
        Some(text) => match serde_json::from_str(text) {
            Ok(Value::Object(m)) => m,
            Ok(_) => bail!("{} is not a JSON object; nothing was changed", path.display()),
            Err(e) => bail!("{} is not valid JSON ({e}); nothing was changed", path.display()),
        },
    };
    let before = settings.clone();
    edit(&mut settings)?;
    if settings == before {
        return Ok(path);
    }
    if let Some(old) = &old {
        backup(&path, old)?;
    } else if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // Written in place, so that a link from a dotfiles folder and the rights of the file stay.
    fs::write(&path, serde_json::to_string_pretty(&settings)? + "\n").with_context(|| format!("{}", path.display()))?;
    Ok(path)
}

/// Keeps the file as it was before the first change.
fn backup(path: &Path, old: &str) -> Result<()> {
    let copy = path.with_extension("json.before-buho");
    if !copy.exists() {
        fs::write(&copy, old).with_context(|| format!("{}", copy.display()))?;
        fs::set_permissions(&copy, fs::metadata(path)?.permissions())?;
    }
    Ok(())
}
