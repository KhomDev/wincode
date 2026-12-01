//! Discovery harness (evidence only, not intended for merge).
//!
//! Byte-level differential against `bincode` 1.3 for the borrowed / container
//! schemas: every input is decoded by both implementations and the outcomes and
//! re-serialized bytes are compared. `PreallocationSizeLimit` on the wincode
//! side is skipped, since the preallocation limit is a documented divergence
//! from bincode (see `wincode::lib` docs) and is a configuration knob.
use {
    bincode::Options,
    std::borrow::Cow,
    std::rc::Rc,
    std::sync::Arc,
};

fn bincode_opts() -> impl Options {
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .with_little_endian()
        .allow_trailing_bytes()
}

fn report<T>(label: &str, bytes: &[u8])
where
    T: for<'de> wincode::SchemaRead<'de, wincode::config::DefaultConfig, Dst = T>
        + wincode::SchemaWrite<wincode::config::DefaultConfig, Src = T>
        + serde::de::DeserializeOwned
        + serde::Serialize,
{
    let w = wincode::deserialize::<T>(bytes);
    let b: Result<T, _> = bincode_opts().deserialize(bytes);
    match (w, b) {
        (Err(wincode::ReadError::PreallocationSizeLimit { .. }), _) => {}
        (Ok(wv), Ok(bv)) => {
            let wb = wincode::serialize(&wv).unwrap();
            let bb = bincode_opts().serialize(&bv).unwrap();
            if wb != bb {
                println!("MISMATCH(re-ser) {label} bytes={bytes:02x?} win={wb:02x?} bin={bb:02x?}");
            }
        }
        (Ok(wv), Err(e)) => println!(
            "MISMATCH(lenient) {label} bytes={bytes:02x?} wincode={:?} bincode_err={e}",
            wincode::serialize(&wv).unwrap()
        ),
        (Err(e), Ok(bv)) => println!(
            "MISMATCH(strict) {label} bytes={bytes:02x?} wincode_err={e} bincode={:?}",
            bincode_opts().serialize(&bv).unwrap()
        ),
        (Err(_), Err(_)) => {}
    }
}

fn report_cow_str(bytes: &[u8]) {
    let w = wincode::deserialize::<Cow<'_, str>>(bytes);
    let b: Result<Cow<'_, str>, _> = bincode_opts().deserialize(bytes);
    match (w, b) {
        (Err(wincode::ReadError::PreallocationSizeLimit { .. }), _) => {}
        (Ok(wv), Ok(bv)) => {
            let wb = wincode::serialize(&wv).unwrap();
            let bb = bincode_opts().serialize(&bv).unwrap();
            if wb != bb {
                println!("MISMATCH(re-ser) Cow<str> bytes={bytes:02x?} win={wb:02x?} bin={bb:02x?}");
            }
        }
        (Ok(wv), Err(e)) => println!(
            "MISMATCH(lenient) Cow<str> bytes={bytes:02x?} wincode_ok bincode_err={e} ({wv:?})"
        ),
        (Err(e), Ok(bv)) => println!(
            "MISMATCH(strict) Cow<str> bytes={bytes:02x?} wincode_err={e} bincode_ok={:?}",
            bincode_opts().serialize(&bv).unwrap()
        ),
        (Err(_), Err(_)) => {}
    }
}

fn report_cow_bytes(bytes: &[u8]) {
    let w = wincode::deserialize::<Cow<'_, [u8]>>(bytes);
    let b: Result<Cow<'_, [u8]>, _> = bincode_opts().deserialize(bytes);
    match (w, b) {
        (Err(wincode::ReadError::PreallocationSizeLimit { .. }), _) => {}
        (Ok(wv), Ok(bv)) => {
            let wb = wincode::serialize(&wv).unwrap();
            let bb = bincode_opts().serialize(&bv).unwrap();
            if wb != bb {
                println!(
                    "MISMATCH(re-ser) Cow<[u8]> bytes={bytes:02x?} win={wb:02x?} bin={bb:02x?}"
                );
            }
        }
        (Ok(wv), Err(e)) => println!(
            "MISMATCH(lenient) Cow<[u8]> bytes={bytes:02x?} wincode_ok bincode_err={e} ({wv:?})"
        ),
        (Err(e), Ok(bv)) => println!(
            "MISMATCH(strict) Cow<[u8]> bytes={bytes:02x?} wincode_err={e} bincode_ok={:?}",
            bincode_opts().serialize(&bv).unwrap()
        ),
        (Err(_), Err(_)) => {}
    }
}

fn corpus() -> Vec<Vec<u8>> {
    let mut corpus: Vec<Vec<u8>> = vec![vec![]];
    for a in 0..=255u8 {
        corpus.push(vec![a]);
    }
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            corpus.push(vec![a, b]);
        }
    }
    // Length prefixes around the interesting boundaries, with tiny payloads.
    for p in [
        0u64,
        1,
        2,
        3,
        4,
        255,
        256,
        65535,
        65536,
        (4 << 20) - 1,
        4 << 20,
        (4 << 20) + 1,
        u32::MAX as u64,
        u64::MAX,
    ] {
        for rem in 0..=4usize {
            for fill in [0x41u8, 0xFF] {
                let mut v = p.to_le_bytes().to_vec();
                v.extend(std::iter::repeat_n(fill, rem));
                corpus.push(v);
            }
        }
    }
    for p in [0u32, 1, 2, u32::MAX] {
        for rem in 0..=2usize {
            let mut v = p.to_le_bytes().to_vec();
            v.extend(std::iter::repeat_n(0x30u8, rem));
            corpus.push(v);
        }
    }
    corpus
}

#[test]
fn decode_differential() {
    let corpus = corpus();
    for bytes in &corpus {
        report::<Vec<u8>>("Vec<u8>", bytes);
        report::<String>("String", bytes);
        report::<Box<[u8]>>("Box<[u8]>", bytes);
        report::<Box<str>>("Box<str>", bytes);
        report::<Rc<str>>("Rc<str>", bytes);
        report::<Arc<str>>("Arc<str>", bytes);
        report::<Option<Vec<u8>>>("Option<Vec<u8>>", bytes);
        report::<Option<String>>("Option<String>", bytes);
        report::<Vec<String>>("Vec<String>", bytes);
        report::<Vec<Option<u8>>>("Vec<Option<u8>>", bytes);
        report::<Vec<Vec<u8>>>("Vec<Vec<u8>>", bytes);
        report::<(u32, String)>("(u32,String)", bytes);
        report::<Vec<u32>>("Vec<u32>", bytes);
        report_cow_str(bytes);
        report_cow_bytes(bytes);
    }
    println!("decode_differential: {} inputs x 15 types", corpus.len());
}
