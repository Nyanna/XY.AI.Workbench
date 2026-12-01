use crate::c::check_file::b::change_check::ChangeCheck;
use crate::c::check_file::a::check_reason::CheckReason;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::a::stamp::Stamp;
use crate::c::check_file::check_file::check_file;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::reason_of::reason_of;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::ops::Sub;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Duration;
use std::time::UNIX_EPOCH;

#[test]
fn pre_epoch_times_do_not_panic() {
    let before = UNIX_EPOCH - Duration::from_secs(5);
    let m = FileMeta {
        size: 1,
        mtime: before,
        ctime: Some(before),
    };
    let mut r = recordChange(m);
    r.reference = before;
    let cur = FileMeta { size: 2, ..m };
    assert_eq!(reason_of(check_file(& r, & cur, None)), CheckReason::SizeDiffers);
    let cur = FileMeta { mtime: UNIX_EPOCH, ..m };
    assert_eq!(reason_of(check_file(& r, & cur, None)), CheckReason::MtimeDiffers);
}
