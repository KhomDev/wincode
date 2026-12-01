//! Discovery harness (evidence only, not intended for merge).
//!
//! Checks the `SchemaWrite::size_of` / `Serialize::serialized_size` contract
//! against the bytes actually written, for dynamic values including nested
//! containers. `serialize` allocates exactly `size_of` bytes and reports
//! `WriteError::WriteSizeLimit` if the value does not fit, so an under-reported
//! size shows up as a write error here.
use {
    std::borrow::Cow,
    std::collections::{BTreeMap, BinaryHeap, HashMap, LinkedList, VecDeque},
    wincode::{SchemaRead, SchemaWrite},
};

fn check<T>(label: &str, src: &T)
where
    T: SchemaWrite<wincode::config::DefaultConfig, Src = T> + ?Sized + std::fmt::Debug,
{
    match (wincode::serialized_size(src), wincode::serialize(src)) {
        (Ok(d), Ok(w)) => {
            if d as usize != w.len() {
                println!(
                    "SIZE MISMATCH {label}: declared={d} written={}",
                    w.len()
                );
            }
        }
        (Ok(d), Err(e)) => println!("WRITE ERR {label}: declared={d} but write failed: {e}"),
        (Err(e), Ok(w)) => println!(
            "DECL ERR {label}: declared failed ({e}) but wrote {} bytes",
            w.len()
        ),
        (Err(_), Err(_)) => {}
    }
}

#[derive(Debug, SchemaWrite, SchemaRead)]
struct Mixed<'a> {
    a: u64,
    b: String,
    c: Vec<u8>,
    d: Option<Vec<String>>,
    e: Cow<'a, str>,
    f: (u8, u16),
    g: [u8; 3],
    h: BTreeMap<u8, u16>,
}

#[derive(Debug, SchemaWrite, SchemaRead)]
enum E {
    A,
    B(u64),
    C { x: Vec<u8>, y: String },
}

#[test]
fn size_matches_written_bytes() {
    for n in [0usize, 1, 2, 7, 8, 1000, 100_000] {
        let v: Vec<u8> = vec![1; n];
        let s: String = "a".repeat(n);
        check::<Vec<u8>>("Vec<u8>", &v);
        check::<[u8]>("[u8]", &v);
        check::<Vec<u32>>("Vec<u32>", &vec![7u32; n]);
        check::<String>("String", &s);
        check::<str>("str", s.as_str());
        check::<Box<str>>("Box<str>", &s.clone().into_boxed_str());
        check::<Box<[u8]>>("Box<[u8]>", &v.clone().into_boxed_slice());
        check::<Cow<'_, str>>("Cow<str> borrowed", &Cow::Borrowed(s.as_str()));
        check::<Cow<'_, str>>("Cow<str> owned", &Cow::Owned(s.clone()));
        check::<Cow<'_, [u8]>>("Cow<[u8]> borrowed", &Cow::Borrowed(v.as_slice()));
        check::<Vec<String>>("Vec<String>", &vec![s.clone(); n.min(2000)]);
        check::<Vec<Cow<'_, str>>>(
            "Vec<Cow<str>>",
            &(0..n.min(2000))
                .map(|_| Cow::Owned(s.clone()))
                .collect::<Vec<_>>(),
        );
        check::<Vec<Vec<u8>>>("Vec<Vec<u8>>", &vec![v.clone(); n.min(2000)]);
        check::<Vec<Option<Vec<u8>>>>(
            "Vec<Option<Vec<u8>>>",
            &(0..n.min(2000))
                .map(|i| if i % 2 == 0 { None } else { Some(v.clone()) })
                .collect::<Vec<_>>(),
        );
        check::<Option<Vec<Vec<u8>>>>(
            "Option<Vec<Vec<u8>>>",
            &Some(vec![v.clone(); n.min(2000)]),
        );
        check::<Vec<(String, Vec<u8>)>>(
            "Vec<(String, Vec<u8>)>",
            &(0..n.min(200))
                .map(|_| (s.clone(), v.clone()))
                .collect::<Vec<_>>(),
        );
        check::<Vec<[u8; 3]>>("Vec<[u8;3]>", &vec![[1u8, 2, 3]; n]);
        check::<Vec<(u8, u8)>>("Vec<(u8,u8)>", &vec![(1u8, 2u8); n]);
        check::<Vec<E>>(
            "Vec<E>",
            &(0..n.min(1000))
                .map(|i| match i % 3 {
                    0 => E::A,
                    1 => E::B(9),
                    _ => E::C {
                        x: v.clone(),
                        y: s.clone(),
                    },
                })
                .collect::<Vec<_>>(),
        );
        check::<VecDeque<u8>>("VecDeque<u8>", &v.iter().copied().collect::<VecDeque<_>>());
        check::<BinaryHeap<u8>>(
            "BinaryHeap<u8>",
            &v.iter().copied().collect::<BinaryHeap<_>>(),
        );
        check::<LinkedList<u8>>(
            "LinkedList<u8>",
            &v.iter().copied().collect::<LinkedList<_>>(),
        );
        check::<BTreeMap<u8, u8>>(
            "BTreeMap<u8,u8>",
            &v.iter()
                .enumerate()
                .map(|(i, b)| (*b, i as u8))
                .collect::<BTreeMap<_, _>>(),
        );
        check::<HashMap<u8, u8>>(
            "HashMap<u8,u8>",
            &v.iter()
                .enumerate()
                .map(|(i, b)| (*b, i as u8))
                .collect::<HashMap<_, _>>(),
        );
        check::<Mixed<'_>>(
            "Mixed",
            &Mixed {
                a: 1,
                b: s.clone(),
                c: v.clone(),
                d: Some(vec![s.clone(); 3]),
                e: Cow::Owned(s.clone()),
                f: (1, 2),
                g: [1, 2, 3],
                h: BTreeMap::from([(1, 2)]),
            },
        );
        check::<(u8, (String, Vec<u8>), [u8; 2])>(
            "nested tuple",
            &(1u8, (s.clone(), v.clone()), [4u8, 5]),
        );
        check::<[Vec<u8>; 2]>("[Vec<u8>;2]", &[v.clone(), v.clone()]);
    }
    println!("size_matches_written_bytes: done");
}
