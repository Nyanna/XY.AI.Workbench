#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_with_encoder::fixture_withEncoder;
use std::option::Option::None;

pub(crate) fn plainEncoder() -> FixtureEncoder {
    fixture_withEncoder(None, &[])
}
