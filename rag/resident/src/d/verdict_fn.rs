use crate::c::assessment::Assessment;
use crate::a::row_metrics::RowMetrics;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::option::Option::None;
use std::string::String;
use std::vec::Vec;

pub(crate) fn verdict(kind: ValidityKind, text: String) -> Assessment {
    Assessment { validity: Validity { kind, text }, rows: Vec::new(), worst_deviation: None }
}
