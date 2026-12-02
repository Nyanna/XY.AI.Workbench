use crate::e::impl_tokenizer_fingerprint_from_loaded::a::fnv1a64_fn::fnv1a64;
use crate::t::entry_id_for::entry_id_for;
use std::vec::Vec;

#[test]
fn hash_is_standard_fnv1a64() {
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn follows_documented_layout() {
    let mut input = Vec::new();
    input.extend_from_slice(&4u64.to_le_bytes());
    input.extend_from_slice(b"docs");
    input.extend_from_slice(&6u64.to_le_bytes());
    input.extend_from_slice(b"a/b.rs");
    input.extend_from_slice(&7u32.to_le_bytes());
    assert_eq!(entry_id_for("docs", "a/b.rs", 7).0, fnv1a64(&input));
}
