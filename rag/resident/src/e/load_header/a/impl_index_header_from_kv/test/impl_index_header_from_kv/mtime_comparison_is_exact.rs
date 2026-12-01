use crate::c::check_file::b::change_check::ChangeCheck;
use crate::c::check_file::a::check_reason::CheckReason;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::a::stamp::Stamp;
use crate::c::check_file::check_file::check_file;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::meta_change::metaChange;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::reason_of::reason_of;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::ops::AddAssign;
use std::option::Option::None;
use std::time::Duration;

#[test]
fn mtime_comparison_is_exact() {
    let r = recordChange(metaChange(5, 100, None));
    let mut cur = metaChange(5, 100, None);
    cur.mtime += Duration::from_nanos(1);
    assert_eq!(reason_of(check_file(& r, & cur, None)), CheckReason::MtimeDiffers);
}
