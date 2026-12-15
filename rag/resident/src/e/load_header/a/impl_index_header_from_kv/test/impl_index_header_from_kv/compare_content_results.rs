use crate::c::compare_content::a::content_check::ContentCheck;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::b::hash_algorithm::HASH_ALGORITHM;
use crate::a::hash_version::HASH_VERSION;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::c::compare_content::compare_content::compare_content;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::header_change::headerChange;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::meta_change::metaChange;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::hash_algorithm_enum::HashAlgorithm::Cryptographic;

#[test]
fn compare_content_results() {
    let good = headerChange(HASH_ALGORITHM, HASH_VERSION);
    let mut r = recordChange(metaChange(1, 1, None));
    assert_eq!(compare_content(& r, & good, 5), ContentCheck::NoComparableHash);
    r.content_hash = Some(5);
    assert_eq!(compare_content(& r, & good, 5), ContentCheck::Unchanged);
    assert_eq!(compare_content(& r, & good, 6), ContentCheck::Changed);
    let wrong_algo = headerChange(Cryptographic, HASH_VERSION);
    assert_eq!(compare_content(& r, & wrong_algo, 5), ContentCheck::NoComparableHash);
    let wrong_version = headerChange(HASH_ALGORITHM, HASH_VERSION + 1);
    assert_eq!(compare_content(& r, & wrong_version, 5), ContentCheck::NoComparableHash);
}
