use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_max_stamp::KEY_MAX_STAMP;
use crate::a::key_model_id::KEY_MODEL_ID;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
use std::clone::Clone;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn from_kv_ignores_unknown_keys_and_last_duplicate_wins() {
    let h = headerIndex();
    let mut kv = h.to_kv();
    kv.push(("ARROW:schema".to_string(), "blob".to_string()));
    kv.insert(0, (KEY_MODEL_ID.to_string(), "stale".to_string()));
    assert_eq!(IndexHeader::from_kv(& kv), Ok(h.clone()));
    kv.push((KEY_MAX_STAMP.to_string(), "5".to_string()));
    assert_eq!(IndexHeader::from_kv(& kv).unwrap().max_stamp, 5);
}
