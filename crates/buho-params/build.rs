//! Turns `hardware/params.toml` into constants: `[motion] settle_off_ms` becomes `MOTION_SETTLE_OFF_MS`.
//!
//! The file is the one of the body this build is for. Without `BUHO_BODY` that is this repository. With it, it is
//! the folder named there (a path from this repository's root, or a whole path): another desk robot with the same
//! mind, such as `../vigia`.

use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let repository = Path::new(&root).join("../..");
    println!("cargo:rerun-if-env-changed=BUHO_BODY");
    let body = match std::env::var("BUHO_BODY") {
        Ok(folder) if !folder.is_empty() => repository.join(folder), // a whole path replaces the root
        _ => repository,
    };
    let path = body.join("hardware/params.toml");
    println!("cargo:rerun-if-changed={}", path.display());
    println!("cargo:rerun-if-changed=build.rs");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => panic!("{}: {e}", path.display()),
    };
    let table: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => panic!("{}: {e}", path.display()),
    };
    let mut out = String::new();
    for (section, body) in &table {
        let Some(body) = body.as_table() else { continue };
        for (key, value) in body {
            let name = format!("{section}_{key}").to_uppercase();
            let Some((ty, val)) = literal(value) else { continue };
            let _ = writeln!(out, "/// `[{section}] {key}`\npub const {name}: {ty} = {val};");
        }
    }
    let to = Path::new(&std::env::var("OUT_DIR").unwrap_or_default()).join("params.rs");
    if let Err(e) = std::fs::write(&to, out) {
        panic!("{}: {e}", to.display());
    }
}

fn literal(v: &toml::Value) -> Option<(String, String)> {
    Some(match v {
        toml::Value::Float(f) => ("f32".into(), format!("{f:?}_f32")),
        toml::Value::Integer(i) if *i >= 0 => ("u32".into(), format!("{i}")),
        toml::Value::Integer(i) => ("i32".into(), format!("{i}")),
        toml::Value::String(s) => ("&str".into(), format!("{s:?}")),
        toml::Value::Boolean(b) => ("bool".into(), format!("{b}")),
        toml::Value::Array(a) => {
            let items: Option<Vec<_>> = a.iter().map(literal).collect();
            let items = items?;
            let ty = items.first()?.0.clone();
            if items.iter().any(|(t, _)| *t != ty) {
                return None;
            }
            let vals: Vec<_> = items.into_iter().map(|(_, v)| v).collect();
            (format!("[{ty}; {}]", vals.len()), format!("[{}]", vals.join(", ")))
        }
        _ => return None,
    })
}
