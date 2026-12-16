use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind::Valid;
use std::string::ToString;

pub(crate) fn valid() -> Validity {
    Validity {
        kind: Valid,
        text: "ok".to_string(),
    }
}
