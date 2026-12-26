//! `buho install login`: starts the daemon when you log in. Writes one small file and says how to switch it on; it switches nothing on itself.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context as _, Result, bail};

const LABEL: &str = "local.buho.daemon";

fn file() -> Result<PathBuf> {
    let home = std::env::home_dir().context("no home folder")?;
    if cfg!(target_os = "macos") {
        Ok(home.join(format!("Library/LaunchAgents/{LABEL}.plist")))
    } else if cfg!(target_os = "linux") {
        Ok(home.join(".config/systemd/user/buho.service"))
    } else {
        bail!("only for macOS and Linux; on Windows put `buho daemon` into the startup folder")
    }
}

/// Writes the file. Returns what to type next.
pub fn install() -> Result<String> {
    let program = std::env::current_exe()?.to_string_lossy().into_owned();
    let path = file()?;
    let (text, next) = if cfg!(target_os = "macos") {
        let program = program.replace('&', "&amp;").replace('<', "&lt;");
        let text = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>{LABEL}</string>
  <key>ProgramArguments</key><array><string>{program}</string><string>daemon</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ProcessType</key><string>Background</string>
</dict></plist>
"#
        );
        (text, format!("launchctl bootstrap gui/$(id -u) '{}'", path.display()))
    } else {
        let text = format!(
            "[Unit]\nDescription=Desk robot\n\n[Service]\nExecStart=\"{program}\" daemon\nRestart=on-failure\n\n[Install]\nWantedBy=default.target\n"
        );
        (text, "systemctl --user enable --now buho".to_owned())
    };
    fs::create_dir_all(path.parent().context("no folder")?)?;
    fs::write(&path, text).with_context(|| format!("{}", path.display()))?;
    Ok(format!("wrote {}\nswitch it on with:\n  {next}", path.display()))
}

/// Removes the file.
pub fn uninstall() -> Result<String> {
    let path = file()?;
    let off = if cfg!(target_os = "macos") {
        format!("launchctl bootout gui/$(id -u)/{LABEL}")
    } else {
        "systemctl --user disable --now buho".to_owned()
    };
    if path.exists() {
        fs::remove_file(&path)?;
        return Ok(format!("removed {}\nif it still runs:\n  {off}", path.display()));
    }
    Ok("nothing to remove".to_owned())
}
