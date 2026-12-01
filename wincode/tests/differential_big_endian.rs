//! Discovery harness (evidence only, not intended for merge).
//!
//! Differential against `bincode` 1.3 with the big-endian fixint configuration,
//! to cover the length-prefix byte order path. `PreallocationSizeLimit` is
//! skipped (documented divergence, configuration knob).
use {
    bincode::Options,
    wincode::config::{Configuration, deserialize, serialize},
};

fn wincode_cfg() -> impl wincode::config::Config {
    Configuration::default()
        .with_big_endian()
        .with_fixint_encoding()
}

fn bincode_opts() -> impl Options {
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .with_big_endian()
        .allow_trailing_bytes()
}

macro_rules! cmp {
    ($ty:ty, $bytes:expr) => {{
        let w = deserialize::<$ty, _>($bytes, wincode_cfg());
        let b: Result<$ty, _> = bincode_opts().deserialize($bytes);
        match (w, b) {
            (Err(wincode::ReadError::PreallocationSizeLimit { .. }), _) => {}
            (Ok(wv), Ok(bv)) => {
                let wb = serialize(&wv, wincode_cfg()).unwrap();
                let bb = bincode_opts().serialize(&bv).unwrap();
                if wb != bb {
                    println!(
                        "MISMATCH(re-ser) {} bytes={:02x?} win={:02x?} bin={:02x?}",
                        stringify!($ty),
                        $bytes,
                        wb,
                        bb
                    );
                }
            }
            (Ok(_), Err(e)) => println!(
                "MISMATCH(lenient) {} bytes={:02x?} bincode_err={e}",
                stringify!($ty),
                $bytes
            ),
            (Err(e), Ok(bv)) => println!(
                "MISMATCH(strict) {} bytes={:02x?} wincode_err={e} bincode_ok={:02x?}",
                stringify!($ty),
                $bytes,
                bincode_opts().serialize(&bv).unwrap()
            ),
            (Err(_), Err(_)) => {}
        }
    }};
}

fn corpus() -> Vec<Vec<u8>> {
    let mut c: Vec<Vec<u8>> = vec![vec![]];
    for a in 0..=255u8 {
        c.push(vec![a]);
    }
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            c.push(vec![a, b]);
        }
    }
    for p in [0u64, 1, 2, 3, 255, 256, u32::MAX as u64, u64::MAX] {
        for rem in 0..=3usize {
            for fill in [0x00u8, 0x41] {
                let mut v = p.to_be_bytes().to_vec();
                v.extend(std::iter::repeat_n(fill, rem));
                c.push(v);
                let mut v = p.to_le_bytes().to_vec();
                v.extend(std::iter::repeat_n(fill, rem));
                c.push(v);
            }
        }
    }
    c
}

#[test]
fn big_endian_differential() {
    let c = corpus();
    for bytes in &c {
        let s = bytes.as_slice();
        cmp!(Vec<u8>, s);
        cmp!(String, s);
        cmp!(Box<[u8]>, s);
        cmp!(Box<str>, s);
        cmp!(Vec<u32>, s);
        cmp!(Option<Vec<u8>>, s);
        cmp!(Vec<String>, s);
        cmp!(u32, s);
        cmp!((u32, u32), s);
    }
    println!("big_endian_differential: {} inputs x 9 types", c.len());
}
