use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::proj_out::PROJ_OUT;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_with_encoder::fixture_withEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::incompatible_reason::incompatible_reason;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::layer_encoder::layerEncoder;
use std::option::Option::None;
use std::string::ToString;

#[test]
fn projection_input_must_match_model_dimension() {
    let mut fx = fixture_withEncoder(None, &[("wide.weight", vec![PROJ_OUT, HIDDENEncoderBuild + 1])]);
    fx.desc.projection_layers = vec![layerEncoder("wide.weight")];
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(reason.contains("inkompatibel"), "{reason}");
    assert!(reason.contains(& (HIDDENEncoderBuild + 1).to_string()), "{reason}");
    assert!(reason.contains(& HIDDENEncoderBuild.to_string()), "{reason}");
}
