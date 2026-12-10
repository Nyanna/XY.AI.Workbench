use crate::b::format_error::FormatError;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::impl_tokenizer_fingerprint_from_loaded::tests::loaded_index_fn::loadedIndex;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn fingerprint_from_loaded_is_deterministic_and_discriminating() {
    let a = TokenizerFingerprint::from_loaded(&loadedIndex("", 8)).unwrap();
    let b = TokenizerFingerprint::from_loaded(&loadedIndex("", 8)).unwrap();
    assert_eq!(a, b);
    assert!(a.as_str().starts_with("fnv1a64:"));
    assert_eq!(TokenizerFingerprint::parse(a.as_str()), Some(a.clone()));
    let other = TokenizerFingerprint::from_loaded(&loadedIndex(",\"world\":3", 8)).unwrap();
    assert_ne!(a, other);
    let shared = Arc::new(loadedIndex("", 8));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || {
                TokenizerFingerprint::from_loaded(&shared).unwrap()
            })
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap(), a);
    }
}
