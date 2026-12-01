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
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn size_then_mtime_then_ctime_order() {
    let r = recordChange(metaChange(5, 100, Some(100)));
    assert_eq!(
        reason_of(check_file(& r, & metaChange(6, 101, Some(101)), None)),
        CheckReason::SizeDiffers
    );
    assert_eq!(
        reason_of(check_file(& r, & metaChange(5, 101, Some(101)), None)),
        CheckReason::MtimeDiffers
    );
    assert_eq!(
        reason_of(check_file(& r, & metaChange(5, 100, Some(101)), None)),
        CheckReason::CtimeDiffers
    );
}
