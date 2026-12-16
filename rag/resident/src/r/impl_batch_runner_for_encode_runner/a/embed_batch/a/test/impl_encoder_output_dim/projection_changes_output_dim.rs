use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::proj_out::PROJ_OUT;
use crate::a::projection::Projection;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind::Cpu;

#[test]
fn projection_changes_output_dim() {
    let fx = with_projection();
    let built = build_encoder(&fx.desc, Cpu).unwrap();
    let p = built.projection().expect("projection");
    assert_eq!(p.input_dim(), HIDDENEncoderBuild);
    assert_eq!(p.output_dim(), PROJ_OUT);
    assert_eq!(built.encoder().output_dim(), PROJ_OUT);
    assert!(! built.is_multi_vector());
}
