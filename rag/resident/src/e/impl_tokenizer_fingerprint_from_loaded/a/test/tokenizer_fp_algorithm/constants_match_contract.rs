use crate::b::hash_algorithm::HASH_ALGORITHM;
use crate::a::hash_version::HASH_VERSION;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::d::impl_index_header_from_descriptor::a::schema_version_index::SCHEMA_VERSIONIndex;
use crate::e::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;

#[test]
fn constants_match_contract() {
    assert_eq!(SCHEMA_VERSIONIndex, 1);
    assert_eq!(HASH_ALGORITHM, HashAlgorithm::Fast64);
    assert_eq!(HASH_VERSION, 1);
    assert_eq!(TOKENIZER_FP_ALGORITHM, "fnv1a64");
}
