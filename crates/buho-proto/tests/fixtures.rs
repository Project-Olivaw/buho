//! Every implementation of the protocol reads `fixtures/`. This is the Rust one.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use buho_proto::{Command, LINE_MAX, PAGE_BYTES, Page, decode, decode_event, encode, encode_event};
use serde_json::Value;

fn rows(name: &str) -> Vec<Value> {
    let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// Every field of `small` is in `big` with the same value; numbers may differ in form (`10` and `10.0`).
fn contains(big: &Value, small: &Value) -> bool {
    small.as_object().unwrap().iter().all(|(k, v)| match (v.as_f64(), big.get(k).and_then(Value::as_f64)) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-4,
        _ => big.get(k) == Some(v),
    })
}

#[test]
fn every_command_is_read_and_written_again() {
    for row in rows("commands.jsonl") {
        let line = row["line"].to_string();
        let (id, command) = decode(line.as_bytes()).unwrap_or_else(|e| panic!("{line}: {e}"));
        let again = encode(&command, id);
        assert!(again.len() <= LINE_MAX && !again.is_empty());
        assert_eq!(decode(&again).unwrap(), (id, command));
        if row["says"] != "Unknown fields are ignored" {
            let again: Value = serde_json::from_slice(&again).unwrap();
            assert!(contains(&again, &row["line"]), "{again} lost something of {line}");
        }
    }
}

#[test]
fn every_event_is_read_and_written_again() {
    for row in rows("events.jsonl") {
        let line = row["line"].to_string();
        let event = decode_event(line.as_bytes()).unwrap_or_else(|e| panic!("{line}: {e}"));
        let again: Value = serde_json::from_slice(&encode_event(&event)).unwrap();
        assert!(contains(&again, &row["line"]) && contains(&row["line"], &again), "{again} is not {line}");
    }
}

#[test]
fn every_wrong_line_is_refused_with_a_reason() {
    for row in rows("refused.jsonl") {
        let line = row["text"].as_str().unwrap();
        let e = decode(line.as_bytes()).expect_err(line);
        let code = serde_json::to_value(e.code).unwrap();
        assert_eq!((&code, e.about), (&row["code"], row["about"].as_str().unwrap()), "{line}");
    }
}

#[test]
fn the_id_survives_a_refusal() {
    let e = decode(br#"{"do":"move","move":"moonwalk","id":44}"#).unwrap_err();
    assert_eq!((e.id, e.about), (Some(44), "move"));
}

#[test]
fn the_longest_line_fits() {
    let page = Page { eye: buho_proto::Eye::Right, page: 7, data: [0xff; PAGE_BYTES] };
    let line = encode(&Command::Page(page), Some(u32::MAX));
    assert!(!line.is_empty() && line.len() < LINE_MAX, "{}", line.len());
}

#[test]
fn random_bytes_never_panic() {
    let mut x = 0x2545_f491_u32;
    let seeds: Vec<String> = rows("commands.jsonl").iter().map(|r| r["line"].to_string()).collect();
    for n in 0..20_000 {
        let mut line = seeds[n % seeds.len()].clone().into_bytes();
        for _ in 0..3 {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let at = x as usize % line.len();
            line[at] = (x >> 11) as u8;
        }
        let _ = decode(&line);
        let _ = decode_event(&line);
    }
}
