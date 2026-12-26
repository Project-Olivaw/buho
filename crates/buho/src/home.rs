//! Where the program keeps its few files: the token and the settings. `~/.config/buho`, or `$BUHO_HOME`.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use serde::{Deserialize, Serialize};

/// Port of the daemon, unless `$BUHO_PORT` says something else.
pub const PORT: u16 = 47_174;

/// What the owner set, kept over a restart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// No sound.
    pub mute: bool,
    /// Displays only.
    pub still: bool,
    /// Brightness of the displays, 1 to 100.
    pub bright: u8,
    /// `22:00-07:30`, local time, or empty for none.
    pub quiet_hours: String,
}

impl Default for Settings {
    fn default() -> Self {
        let bright = buho_params::BEHAVIOUR_BRIGHT_PERCENT as u8;
        Self { mute: true, still: false, bright, quiet_hours: String::new() }
    }
}

/// The folder. It is not created here.
pub fn folder() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("BUHO_HOME").filter(|d| !d.is_empty()) {
        return Ok(dir.into());
    }
    let home = std::env::home_dir().context("no home folder; set BUHO_HOME")?;
    Ok(home.join(".config/buho"))
}

/// The port to use.
pub fn port() -> u16 {
    std::env::var("BUHO_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(PORT)
}

/// The token, if a daemon ran here before.
pub fn token() -> Result<String> {
    let path = folder()?.join("token");
    let text = fs::read_to_string(&path).with_context(|| format!("{}", path.display()))?;
    Ok(text.trim().to_owned())
}

/// The token for the daemon, made at the first start. Only the owner can read the file.
pub fn token_or_new() -> Result<String> {
    let dir = folder()?;
    make_private_folder(&dir)?;
    if let Ok(t) = token()
        && t.len() == 64
    {
        restrict(&dir.join("token"), 0o600)?;
        return Ok(t);
    }
    let mut raw = [0u8; 32];
    if let Err(e) = getrandom::fill(&mut raw) {
        bail!("no random numbers: {e}");
    }
    let token = raw.iter().fold(String::new(), |t, b| format!("{t}{b:02x}"));
    write_private(&dir.join("token"), &token)?;
    Ok(token)
}

/// Reads the settings. A broken file is an error and is never replaced.
pub fn settings() -> Result<Settings> {
    let path = folder()?.join("settings.toml");
    match fs::read_to_string(&path) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("{}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(e).with_context(|| format!("{}", path.display())),
    }
}

/// Writes the settings.
pub fn save(settings: &Settings) -> Result<()> {
    write_private(&folder()?.join("settings.toml"), &toml::to_string(settings)?)
}

fn make_private_folder(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| format!("{}", dir.display()))?;
    restrict(dir, 0o700)
}

/// Writes next to the old file and swaps, so that nobody ever reads half of it. The file is private from its first byte.
fn write_private(path: &Path, text: &str) -> Result<()> {
    let new = path.with_extension("new");
    let _ = fs::remove_file(&new);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&new).with_context(|| format!("{}", new.display()))?;
    writeln!(file, "{}", text.trim_end())?;
    fs::rename(&new, path).with_context(|| format!("{}", path.display()))
}

#[cfg(unix)]
fn restrict(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).with_context(|| format!("{}", path.display()))
}

#[cfg(not(unix))]
fn restrict(_: &Path, _: u32) -> Result<()> {
    Ok(()) // the folder of a Windows user is private already
}
