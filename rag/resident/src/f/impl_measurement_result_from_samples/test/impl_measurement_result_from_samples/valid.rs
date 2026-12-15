use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::string::ToString;
use crate::a::validity_kind::ValidityKind::Valid;

pub(crate) fn valid() -> Validity {
    Validity {
        kind: Valid,
        text: "ok".to_string(),
    }
}
