//! Discovery harness (evidence only, not intended for merge).
//!
//! Byte-level differential against `bincode` 1.3 for derived shapes: enums with
//! explicit discriminants, enums whose variants all serialize to the same size
//! (statically sized `TypeMeta`), nested `Option`/`Vec` of containers, borrowed
//! fields and other builtins. `PreallocationSizeLimit` is skipped (documented
//! divergence, configuration knob).
use {
    bincode::Options,
    std::borrow::Cow,
    wincode::{SchemaRead, SchemaWrite},
};

fn opts() -> impl Options {
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .with_little_endian()
        .allow_trailing_bytes()
}

macro_rules! cmp {
    ($label:expr, $ty:ty, $bytes:expr) => {{
        let w = wincode::deserialize::<$ty>($bytes);
        let b: Result<$ty, _> = opts().deserialize($bytes);
        match (w, b) {
            (Err(wincode::ReadError::PreallocationSizeLimit { .. }), _) => {}
            (Ok(wv), Ok(bv)) => {
                let wb = wincode::serialize(&wv).unwrap();
                let bb = opts().serialize(&bv).unwrap();
                if wb != bb {
                    println!(
                        "MISMATCH(re-ser) {} {} bytes={:02x?} win={:02x?} bin={:02x?}",
                        $label,
                        stringify!($ty),
                        $bytes,
                        wb,
                        bb
                    );
                }
            }
            (Ok(_), Err(e)) => println!(
                "MISMATCH(lenient) {} {} bytes={:02x?} bincode_err={e}",
                $label,
                stringify!($ty),
                $bytes
            ),
            (Err(e), Ok(bv)) => println!(
                "MISMATCH(strict) {} {} bytes={:02x?} wincode_err={e} bincode_ok={:02x?}",
                $label,
                stringify!($ty),
                $bytes,
                opts().serialize(&bv).unwrap()
            ),
            (Err(_), Err(_)) => {}
        }
    }};
}

#[derive(Debug, PartialEq, SchemaWrite, SchemaRead, serde::Serialize, serde::Deserialize)]
#[repr(u32)]
enum ExplicitDiscriminants {
    A = 5,
    B = 7,
    C(u32) = 9,
}

#[derive(Debug, PartialEq, SchemaWrite, SchemaRead, serde::Serialize, serde::Deserialize)]
enum UniformVariants {
    A(u64),
    B(u32, u32),
    C { x: u32, y: u32 },
}

#[derive(Debug, PartialEq, SchemaWrite, SchemaRead, serde::Serialize, serde::Deserialize)]
enum UnitVariants {
    A,
    B,
    C,
}

#[derive(Debug, PartialEq, SchemaWrite, SchemaRead, serde::Serialize, serde::Deserialize)]
struct Borrowed<'a> {
    s: &'a str,
    b: &'a [u8],
}

#[derive(Debug, PartialEq, SchemaWrite, SchemaRead, serde::Serialize, serde::Deserialize)]
struct Nested<'a> {
    opt: Option<Vec<String>>,
    cow: Option<Cow<'a, str>>,
    vv: Vec<Vec<u8>>,
    tup: (u8, Option<u8>),
}

#[derive(Debug, PartialEq, SchemaWrite, SchemaRead, serde::Serialize, serde::Deserialize)]
struct OptBorrowed<'a> {
    a: Option<&'a str>,
    v: Vec<&'a str>,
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
    for tag in 0u32..=4 {
        for rem in 0..=12usize {
            let mut v = tag.to_le_bytes().to_vec();
            v.extend(std::iter::repeat_n(0x00u8, rem));
            c.push(v);
            let mut v = tag.to_le_bytes().to_vec();
            v.extend(std::iter::repeat_n(0x41u8, rem));
            c.push(v);
        }
    }
    for p in [
        0u64,
        1,
        2,
        3,
        4,
        256,
        (4 << 20) - 1,
        4 << 20,
        (4 << 20) + 1,
        u64::MAX,
    ] {
        for rem in 0..=6usize {
            for fill in [0x00u8, 0x41, 0xFF] {
                let mut v = p.to_le_bytes().to_vec();
                v.extend(std::iter::repeat_n(fill, rem));
                c.push(v);
            }
        }
    }
    c
}

#[test]
fn derived_shapes_differential() {
    let c = corpus();
    for bytes in &c {
        cmp!("le", ExplicitDiscriminants, bytes);
        cmp!("le", UniformVariants, bytes);
        cmp!("le", UnitVariants, bytes);
        cmp!("le", Option<UnitVariants>, bytes);
        cmp!("le", Option<ExplicitDiscriminants>, bytes);
        cmp!("le", Result<u32, String>, bytes);
        cmp!("le", std::num::NonZeroU32, bytes);
        cmp!("le", char, bytes);
        cmp!("le", bool, bytes);
        cmp!("le", (u8, u8, u8), bytes);
        cmp!("le", [[u8; 2]; 2], bytes);
        cmp!("le", std::collections::BTreeMap<u8, u8>, bytes);
        cmp!("le", std::time::Duration, bytes);
        cmp!("le", Borrowed<'_>, bytes);
        cmp!("le", Nested<'_>, bytes);
        cmp!("le", OptBorrowed<'_>, bytes);
    }
    println!("derived_shapes_differential: {} inputs x 16 types", c.len());
}
