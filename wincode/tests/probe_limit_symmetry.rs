//! Discovery harness (evidence only, not intended for merge).
//!
//! Prints the write-side and read-side preallocation-limit behaviour of the
//! borrowed schemas (`str`, `[T]`, `Cow`) next to their owned counterparts
//! (`String`, `Vec<T>`, `Box<str>`), for a payload just above the default
//! preallocation limit.
use wincode::{SchemaRead, SchemaWrite, config::DefaultConfig};

const LIMIT: usize = 4 << 20;

fn show_write<T>(label: &str, src: &T)
where
    T: SchemaWrite<DefaultConfig, Src = T> + ?Sized,
{
    match wincode::serialize(src) {
        Ok(bytes) => println!("  {label:<30} serialize=Ok({} bytes)", bytes.len()),
        Err(e) => println!("  {label:<30} serialize=Err({e})"),
    }
}

macro_rules! show_read {
    ($label:expr, $ty:ty, $bytes:expr) => {{
        match wincode::deserialize::<$ty>($bytes) {
            Ok(_) => println!("  {:<30} deserialize=Ok", $label),
            Err(e) => println!("  {:<30} deserialize=Err({})", $label, e),
        }
    }};
}

#[test]
fn limit_symmetry() {
    println!("DEFAULT_PREALLOCATION_SIZE_LIMIT = {LIMIT}");
    let big_str = "x".repeat(LIMIT + 1);
    let big_vec: Vec<u8> = vec![7u8; LIMIT + 1];
    let big_slice: &[u8] = &big_vec;
    let big_strings: Vec<String> = (0..=LIMIT).map(|_| String::new()).collect();
    let big_str_slice: &[String] = &big_strings;
    let boxed: Box<str> = big_str.clone().into_boxed_str();
    let cow_owned: std::borrow::Cow<'_, str> = std::borrow::Cow::Owned(big_str.clone());
    let cow_bytes: std::borrow::Cow<'_, [u8]> = std::borrow::Cow::Borrowed(big_slice);

    println!("serialize:");
    show_write::<str>("str", big_str.as_str());
    show_write::<String>("String", &big_str);
    show_write::<Box<str>>("Box<str>", &boxed);
    show_write::<std::borrow::Cow<'_, str>>("Cow<str>::Owned", &cow_owned);
    show_write::<Vec<u8>>("Vec<u8>", &big_vec);
    show_write::<[u8]>("[u8] (slice)", big_slice);
    show_write::<std::borrow::Cow<'_, [u8]>>("Cow<[u8]>", &cow_bytes);
    show_write::<Vec<String>>("Vec<String>, 4MiB+1 empty", &big_strings);
    show_write::<[String]>("[String], 4MiB+1 empty", big_str_slice);

    let mut str_bytes = Vec::new();
    <str as SchemaWrite<DefaultConfig>>::write(&mut str_bytes, big_str.as_str()).unwrap();
    println!("str payload: {} bytes", str_bytes.len());
    show_read!("  String", String, &str_bytes);
    show_read!("  Box<str>", Box<str>, &str_bytes);
    show_read!("  &str", &str, &str_bytes);

    let mut slice_bytes = Vec::new();
    <[u8] as SchemaWrite<DefaultConfig>>::write(&mut slice_bytes, big_slice).unwrap();
    println!("[u8] payload: {} bytes", slice_bytes.len());
    show_read!("  Vec<u8>", Vec<u8>, &slice_bytes);
    show_read!("  &[u8]", &[u8], &slice_bytes);

    let mut strings_bytes = Vec::new();
    <[String] as SchemaWrite<DefaultConfig>>::write(&mut strings_bytes, big_str_slice).unwrap();
    println!("[String] payload: {} bytes", strings_bytes.len());
    show_read!("  Vec<String>", Vec<String>, &strings_bytes);
}
