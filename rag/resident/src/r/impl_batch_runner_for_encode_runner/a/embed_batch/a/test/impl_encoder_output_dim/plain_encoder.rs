use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_with_encoder::fixture_withEncoder;
use std::option::Option::None;

pub(crate) fn plainEncoder() -> FixtureEncoder {
    fixture_withEncoder(None, &[])
}
