use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::fingerprint_index::fingerprintIndex;
use std::option::Option::Some;

#[test]
fn fingerprint_format_and_parse() {
    assert_eq!(fingerprintIndex().as_str(), "fnv1a64:000000000000002a");
    assert_eq!(TokenizerFingerprint::new("x", u64::MAX).as_str(), "x:ffffffffffffffff");
    let fp = fingerprintIndex();
    assert_eq!(TokenizerFingerprint::parse(fp.as_str()), Some(fp));
    assert!(TokenizerFingerprint::parse("a:b:0123456789abcdef").is_none());
    for bad in [
        "",
        ":0123456789abcdef",
        "fnv1a64",
        "fnv1a64:",
        "fnv1a64:0123456789abcde",
        "fnv1a64:0123456789abcdef0",
        "fnv1a64:0123456789ABCDEF",
        "fnv1a64:0123456789abcdeg",
        "fnv1a64: 123456789abcdef",
    ] {
        assert!(TokenizerFingerprint::parse(bad).is_none(), "{bad}");
    }
}
