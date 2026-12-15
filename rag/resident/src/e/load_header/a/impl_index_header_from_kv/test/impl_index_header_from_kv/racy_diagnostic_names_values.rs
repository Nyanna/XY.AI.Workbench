use crate::c::check_file::b::change_check::ChangeCheck;
use crate::c::check_file::a::check_reason::CheckReason;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::a::stamp::Stamp;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::at_::at;
use crate::c::check_file::check_file::check_file;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::meta_change::metaChange;
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::record_change::recordChange;
use std::option::Option::None;
use crate::c::check_file::b::change_check::ChangeCheck::ContentCheckRequired;
use crate::c::check_file::b::change_check::ChangeCheck::Unchanged;

#[test]
fn racy_diagnostic_names_values() {
    let m = metaChange(5, 100, None);
    let mut r = recordChange(m);
    r.reference = at(101);
    match check_file(&r, &m, None) {
        ContentCheckRequired { reason, diagnostic } => {
            assert_eq!(reason, CheckReason::Racy);
            assert!(diagnostic.contains("mtime=100."));
            assert!(diagnostic.contains("ctime=keine"));
            assert!(diagnostic.contains("Referenzzeitpunkt=101."));
            assert!(diagnostic.contains("Fenster=2s"));
        }
        Unchanged => panic!("expected racy"),
    }
}
