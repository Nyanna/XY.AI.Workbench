use crate::c::check_file::b::change_check::ChangeCheck;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::a::stamp::Stamp;
use crate::c::check_file::check_file::check_file;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::meta_change::metaChange;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn unchanged_requires_equal_meta_and_not_racy() {
    let m = metaChange(5, 100, Some(100));
    let r = recordChange(m);
    assert_eq!(check_file(& r, & m, None), ChangeCheck::Unchanged);
}
