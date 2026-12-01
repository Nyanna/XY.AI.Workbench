use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::string::String;

pub(crate) fn validity(kind: ValidityKind) -> Validity {
    Validity {
        kind,
        text: String::new(),
    }
}
