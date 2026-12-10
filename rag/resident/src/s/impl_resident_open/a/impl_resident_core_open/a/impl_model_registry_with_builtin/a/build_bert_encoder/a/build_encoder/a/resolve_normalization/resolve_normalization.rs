use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::resolve_normalization::a::default_normalization::DEFAULT_NORMALIZATION;
use crate::a::normalization::Normalization;
use std::option::Option;

pub(crate) fn resolve_normalization(n: Option<Normalization>) -> Normalization {
    n.unwrap_or(DEFAULT_NORMALIZATION)
}

#[cfg(test)]
#[path = "test/resolve_normalization.rs"]
mod tests;
