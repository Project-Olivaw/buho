//! Puts the files of `sim/` into the program: the page, and the meshes in `sim/assets/` when they are there.
//!
//! The meshes are the ones of the body this build is for, see `crates/buho-params`: with `BUHO_BODY` they come from
//! that folder's `sim/assets/`.

use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let repository = Path::new(&root).join("../..");
    println!("cargo:rerun-if-env-changed=BUHO_BODY");
    let body = match std::env::var("BUHO_BODY") {
        Ok(folder) if !folder.is_empty() => repository.join(folder),
        _ => repository.clone(),
    };
    let mut out = String::from("/// Name in the address, content.\nconst FILES: &[(&str, &[u8])] = &[\n");
    for (dir, prefix) in [(repository.join("sim/web"), ""), (body.join("sim/assets"), "assets/")] {
        println!("cargo:rerun-if-changed={}", dir.display());
        let mut names: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
        names.sort();
        for path in names.iter().filter(|p| p.is_file()) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let known = [".html", ".css", ".js", ".json", ".svg", ".stl"].iter().any(|e| name.ends_with(e));
            if known && let Ok(path) = path.canonicalize() {
                println!("cargo:rerun-if-changed={}", path.display());
                let _ = writeln!(
                    out,
                    "    ({:?}, include_bytes!({:?})),",
                    format!("{prefix}{name}"),
                    path.display().to_string()
                );
            }
        }
    }
    out.push_str("];\n");
    let to = Path::new(&std::env::var("OUT_DIR").unwrap_or_default()).join("web_files.rs");
    if let Err(e) = std::fs::write(&to, out) {
        panic!("{}: {e}", to.display());
    }
}
