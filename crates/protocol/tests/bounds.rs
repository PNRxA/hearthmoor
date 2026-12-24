//! What a client believes of a server that wants to freeze it.

mod flood;

use flood::*;
use hm_protocol::*;
use hm_words::{Catalog, english, read};
use serde_json::Value;
use std::time::Instant;

fn texts<'a>(v: &'a Value, all: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => all.push(s),
        Value::Array(a) => a.iter().for_each(|v| texts(v, all)),
        Value::Object(o) => o.values().for_each(|v| texts(v, all)),
        _ => {}
    }
}

/// Every message there is, as bad as it gets, up to where the client has read all of it. Without bounds this takes hours.
#[test]
fn no_message_takes_long() {
    let pseudo = Catalog::pseudo();
    let start = Instant::now();
    let mut slowest = (0, String::new());
    for kind in 0..kinds().len() {
        for shape in SHAPES {
            let bytes = encode(&flood_from(kind, *shape, MAX_SERVER_FRAME * 9 / 10, 0));
            assert!(bytes.len() <= MAX_SERVER_FRAME, "{}", bytes.len());
            let mut msg: ServerMsg = decode(&bytes).unwrap();
            let t = Instant::now();
            bound(&mut msg);
            let bytes = encode(&msg);
            let value = serde_json::to_value(&msg).unwrap();
            let mut all = Vec::new();
            texts(&value, &mut all);
            let mut read_all = 0;
            for text in &all {
                assert!(text.len() <= 8 * 1024, "{}", text.len());
                let (a, b) = (english(text), read(text, &pseudo));
                assert!(a.len().max(b.len()) <= 8 * 1024);
                assert!(a.len() <= 100 + 3 * text.len(), "{} of {}", a.len(), text.len());
                read_all += a.len();
            }
            let name = format!("{msg:?}");
            let name = &name[..name.find([' ', '(']).unwrap_or(name.len())];
            let took = t.elapsed().as_millis();
            let what = format!(
                "{name} {shape:?}: {} bytes, {} texts, {read_all} read",
                bytes.len(),
                all.len()
            );
            if took > slowest.0 {
                slowest = (took, what);
            }
            // What is within bounds stays as it is.
            let mut again = decode(&bytes).unwrap();
            bound(&mut again);
            assert!(encode(&again) == bytes, "{name}");
        }
    }
    let took = start.elapsed();
    println!("{took:?}, slowest {} ms: {}", slowest.0, slowest.1);
    // It takes about 3 seconds. Anything quadratic takes minutes.
    assert!(took.as_secs() < 40, "{took:?}, slowest {} ms: {}", slowest.0, slowest.1);
}
