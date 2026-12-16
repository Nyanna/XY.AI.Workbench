use crate::c::assessment::Assessment;
use crate::d::verdict_fn::verdict;
use crate::a::validity_kind::ValidityKind::Degenerate;
use std::string::String;

pub(crate) fn degenerate(text: String) -> Assessment {
    verdict(Degenerate, text)
}
