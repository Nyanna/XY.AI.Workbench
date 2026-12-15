use crate::a::fingerprint::Fingerprint;
use std::convert::Into;
use std::default::Default;

pub(crate) fn fingerprint() -> Fingerprint {
    Fingerprint {
        model_id: "model".into(),
        subengine: "cpu".into(),
        execution: "similarity-v1".into(),
        model_revision: "original".into(),
        ..Fingerprint::default()
    }
}
