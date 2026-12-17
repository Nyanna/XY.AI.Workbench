use crate::c::check_file::b::change_check::ChangeCheck;
use crate::c::check_file::a::check_reason::CheckReason;
use crate::c::check_file::b::change_check::ChangeCheck::ContentCheckRequired;
use std::string::String;

pub(crate) fn requiredCheck(reason: CheckReason, diagnostic: String) -> ChangeCheck {
    ContentCheckRequired {
        reason,
        diagnostic,
    }
}
