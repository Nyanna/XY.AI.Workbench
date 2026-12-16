use crate::a::discard_reason::DiscardReason;
use crate::a::discard_reason::DiscardReason::ExceedsMax;
use crate::a::discard_reason::DiscardReason::Failed;
use crate::a::discard_reason::DiscardReason::NonFinite;
use crate::a::discard_reason::DiscardReason::Other;
use std::clone::Clone;
use std::string::String;
use std::string::ToString;

pub(crate) fn discard_text(reason: &DiscardReason) -> String {
    match reason {
        Failed(m) => format!("failed: {m}"),
        NonFinite => "non-finite deviation".to_string(),
        ExceedsMax => "exceeds max deviation".to_string(),
        Other(m) => m.clone(),
    }
}
