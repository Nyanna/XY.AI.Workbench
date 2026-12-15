use crate::a::kernel_score_dot::KERNEL_SCORE_DOT;
use crate::a::resource_kind::ResourceKind;
use std::collections::HashMap;
use std::convert::From;
use std::string::String;
use std::string::ToString;
use crate::a::resource_kind::ResourceKind::Scorer;

pub(crate) fn default_kernel_names() -> HashMap<ResourceKind, String> {
    HashMap::from([(Scorer, KERNEL_SCORE_DOT.to_string())])
}

#[cfg(test)]
#[path = "test/default_kernel_names.rs"]
mod tests;
