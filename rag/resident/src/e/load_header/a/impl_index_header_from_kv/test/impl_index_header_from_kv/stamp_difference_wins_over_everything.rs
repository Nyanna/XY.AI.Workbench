use crate::c::check_file::b::change_check::ChangeCheck;
use crate::c::check_file::a::check_reason::CheckReason;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::a::stamp::Stamp;
use crate::c::check_file::check_file::check_file;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::meta_change::metaChange;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::option::Option::None;
use std::option::Option::Some;
use crate::c::check_file::b::change_check::ChangeCheck::ContentCheckRequired;
use crate::c::check_file::b::change_check::ChangeCheck::Unchanged;

#[test]
fn stamp_difference_wins_over_everything() {
    let m = metaChange(5, 100, Some(100));
    let mut r = recordChange(m);
    r.stamp = Some(Stamp(1));
    let other = metaChange(6, 101, None);
    match check_file(&r, &other, Some(Stamp(2))) {
        ContentCheckRequired { reason, diagnostic } => {
            assert_eq!(reason, CheckReason::StampDiffers);
            assert!(diagnostic.contains('1') && diagnostic.contains('2'));
        }
        Unchanged => panic!("expected content check"),
    }
}
