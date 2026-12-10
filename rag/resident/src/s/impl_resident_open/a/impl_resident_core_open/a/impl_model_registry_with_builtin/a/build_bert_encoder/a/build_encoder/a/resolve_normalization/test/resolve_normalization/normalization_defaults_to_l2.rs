use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::resolve_normalization::a::default_normalization::DEFAULT_NORMALIZATION;
use crate::a::normalization::Normalization;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::resolve_normalization::resolve_normalization::resolve_normalization;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn normalization_defaults_to_l2() {
    assert_eq!(DEFAULT_NORMALIZATION, Normalization::L2);
    assert_eq!(resolve_normalization(None), Normalization::L2);
    assert_eq!(resolve_normalization(Some(Normalization::None)), Normalization::None);
    assert_eq!(resolve_normalization(Some(Normalization::L2)), Normalization::L2);
}
