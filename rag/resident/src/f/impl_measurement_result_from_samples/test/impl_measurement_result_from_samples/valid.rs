use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::string::ToString;

pub(crate) fn valid() -> Validity {
    Validity {
        kind: ValidityKind::Valid,
        text: "ok".to_string(),
    }
}
