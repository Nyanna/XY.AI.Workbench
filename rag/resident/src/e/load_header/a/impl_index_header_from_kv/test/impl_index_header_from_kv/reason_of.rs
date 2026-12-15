use crate::c::check_file::b::change_check::ChangeCheck;
use crate::c::check_file::a::check_reason::CheckReason;
use crate::c::check_file::b::change_check::ChangeCheck::ContentCheckRequired;
use crate::c::check_file::b::change_check::ChangeCheck::Unchanged;

pub(crate) fn reason_of(c: ChangeCheck) -> CheckReason {
    match c {
        ContentCheckRequired { reason, diagnostic } => {
            assert!(! diagnostic.is_empty());
            reason
        }
        Unchanged => panic!("expected content check"),
    }
}
