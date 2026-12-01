use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::at_::at;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::meta_change::metaChange;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::option::Option::Some;

#[test]
fn racy_uses_later_of_mtime_and_ctime() {
    let mut r = recordChange(metaChange(1, 10, Some(99)));
    r.reference = at(100);
    assert!(r.is_racy());
    r.meta.ctime = Some(at(10));
    assert!(! r.is_racy());
    r.meta.mtime = at(99);
    assert!(r.is_racy());
}
