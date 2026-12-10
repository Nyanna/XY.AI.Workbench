use crate::b::hash_algorithm::HASH_ALGORITHM;
use crate::a::hash_version::HASH_VERSION;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_index_header_from_descriptor::a::schema_version_index::SCHEMA_VERSIONIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;

#[test]
fn constants_match_contract() {
    assert_eq!(SCHEMA_VERSIONIndex, 2);
    assert_eq!(HASH_ALGORITHM, HashAlgorithm::Fast64);
    assert_eq!(HASH_VERSION, 1);
    assert_eq!(TOKENIZER_FP_ALGORITHM, "fnv1a64");
}
