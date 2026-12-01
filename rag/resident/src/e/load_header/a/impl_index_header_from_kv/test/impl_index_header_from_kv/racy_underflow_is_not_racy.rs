use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::c::check_file::a::racy_window::RACY_WINDOW;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::ops::Sub;
use std::option::Option::None;
use std::time::Duration;
use std::time::UNIX_EPOCH;

#[test]
fn racy_underflow_is_not_racy() {
    let (mut lo, mut hi) = (0u64, i64::MAX as u64);
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if UNIX_EPOCH.checked_sub(Duration::from_secs(mid)).is_some() {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let earliest = UNIX_EPOCH - Duration::from_secs(lo);
    let mut r = recordChange(FileMeta {
        size: 1,
        mtime: earliest,
        ctime: None,
    });
    r.reference = earliest;
    assert!(r.reference.checked_sub(RACY_WINDOW).is_none());
    assert!(! r.is_racy());
}
