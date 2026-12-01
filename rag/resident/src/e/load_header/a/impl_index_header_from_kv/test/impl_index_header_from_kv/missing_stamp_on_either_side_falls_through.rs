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
fn missing_stamp_on_either_side_falls_through() {
    let m = metaChange(5, 100, Some(100));
    let mut r = recordChange(m);
    r.stamp = Some(Stamp(1));
    assert_eq!(check_file(& r, & m, None), ChangeCheck::Unchanged);
    r.stamp = None;
    assert_eq!(check_file(& r, & m, Some(Stamp(2))), ChangeCheck::Unchanged);
}
