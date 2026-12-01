use crate::b::hash_algorithm::HASH_ALGORITHM;
use crate::a::hash_version::HASH_VERSION;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::c::compare_content::a::hash_matches_header::hash_matches_header;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::header_change::headerChange;

#[test]
fn header_matching() {
    assert!(hash_matches_header(& headerChange(HASH_ALGORITHM, HASH_VERSION)));
    assert!(! hash_matches_header(& headerChange(HashAlgorithm::Fast128, HASH_VERSION)));
    assert!(! hash_matches_header(& headerChange(HASH_ALGORITHM, HASH_VERSION + 1)));
}
