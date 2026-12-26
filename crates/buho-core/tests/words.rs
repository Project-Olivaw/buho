//! `fixtures/words.json` has every name of the protocol, for the SDKs. This test keeps it equal to the code.
//! After a change: `BUHO_WRITE_WORDS=1 cargo test -p buho-core --test words`.

use buho_proto::{BenchPart, Icon, LINE_MAX, MoveName, Priority, SoundName, State, TEXT_MAX, TouchKind, VERSION};

#[test]
#[allow(clippy::expect_used)]
fn words_json_is_up_to_date() {
    let list = |name: &str, words: Vec<&str>| format!("  \"{name}\": [\"{}\"]", words.join("\", \""));
    macro_rules! slugs {
        ($t:ident) => {
            $t::ALL.iter().map(|w| w.slug()).collect()
        };
    }
    let lines = [
        format!("  \"version\": {VERSION}"),
        format!("  \"line_max\": {LINE_MAX}"),
        format!("  \"text_max\": {TEXT_MAX}"),
        list("states", slugs!(State)),
        list("priorities", slugs!(Priority)),
        list("icons", slugs!(Icon)),
        list("faces", buho_core::FACES.to_vec()),
        list("moves", slugs!(MoveName)),
        list("sounds", slugs!(SoundName)),
        list("touches", slugs!(TouchKind)),
        list("bench", slugs!(BenchPart)),
    ];
    let new = format!("{{\n{}\n}}\n", lines.join(",\n"));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/words.json");
    if std::env::var_os("BUHO_WRITE_WORDS").is_some() {
        std::fs::write(path, &new).expect("cannot write");
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), new, "see the first lines of this test");
}
