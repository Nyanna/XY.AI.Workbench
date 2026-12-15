use crate::c::assessment::Assessment;
use crate::a::validity_kind::ValidityKind;
use crate::d::verdict_fn::verdict;
use std::convert::Into;
use std::string::String;
use std::string::ToString;
use crate::a::validity_kind::ValidityKind::ExecutionFailed;

pub(crate) fn execution_failed(text: impl Into<String>) -> Assessment {
    let mut text = text.into();
    if text.is_empty() {
        text = "execution failed".to_string();
    }
    verdict(ExecutionFailed, text)
}
