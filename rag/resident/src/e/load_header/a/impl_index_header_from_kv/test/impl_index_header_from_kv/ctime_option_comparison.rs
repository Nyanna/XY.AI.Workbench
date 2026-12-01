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
fn ctime_option_comparison() {
    let none = recordChange(metaChange(5, 100, None));
    assert_eq!(check_file(& none, & metaChange(5, 100, None), None), ChangeCheck::Unchanged);
    assert_eq!(
        reason_of(check_file(& none, & metaChange(5, 100, Some(100)), None)),
        CheckReason::CtimeDiffers
    );
    let some = recordChange(metaChange(5, 100, Some(100)));
    assert_eq!(
        reason_of(check_file(& some, & metaChange(5, 100, None), None)),
        CheckReason::CtimeDiffers
    );
}
