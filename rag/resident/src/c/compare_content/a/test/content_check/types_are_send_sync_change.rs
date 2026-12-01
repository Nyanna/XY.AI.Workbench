use crate::c::check_file::b::change_check::ChangeCheck;
use crate::c::check_file::a::check_reason::CheckReason;
use crate::c::compare_content::a::content_check::ContentCheck;
use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncChange() {
    fn assert_traits<T: Send + Sync + 'static>() {}
    assert_traits::<FileMeta>();
    assert_traits::<FileRecord>();
    assert_traits::<CheckReason>();
    assert_traits::<ChangeCheck>();
    assert_traits::<ContentCheck>();
}
