use crate::a::validity_kind::ValidityKind::Valid;
use crate::b::validity::Validity;
use std::string::ToString;

pub(crate) fn valid() -> Validity {
    Validity {
        kind: Valid,
        text: "ok".to_string(),
    }
}
