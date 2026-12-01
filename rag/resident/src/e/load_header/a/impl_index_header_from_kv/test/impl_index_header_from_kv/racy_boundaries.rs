use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::at_::at;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::meta_change::metaChange;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::option::Option::None;

#[test]
fn racy_boundaries() {
    let mut r = recordChange(metaChange(1, 0, None));
    r.reference = at(100);
    for (mtime, expected) in [
        (97, false),
        (98, true),
        (99, true),
        (100, true),
        (101, true),
    ] {
        r.meta.mtime = at(mtime);
        assert_eq!(r.is_racy(), expected, "mtime {mtime}");
    }
}
