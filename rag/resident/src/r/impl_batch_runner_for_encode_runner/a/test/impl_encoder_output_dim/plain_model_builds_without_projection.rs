use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;

#[test]
fn plain_model_builds_without_projection() {
    let fx = plainEncoder();
    let built = build_encoder(&fx.desc, DeviceClass::Cpu).unwrap();
    assert!(built.projection().is_none());
    assert!(! built.is_multi_vector());
    assert_eq!(built.encoder().output_dim(), fx.desc.dimension);
    assert_eq!(built.encoder().storage_dtype(), DTypeD::F32);
    assert_eq!(built.storage_dtype(), DTypeD::F32);
    assert_eq!(built.device_class(), DeviceClass::Cpu);
    assert_eq!(built.compute_dtype(), fx.desc.compute_dtype(DeviceClass::Cpu));
    assert_eq!(built.compute_dtype(), built.model().compute_dtype());
    assert_eq!(built.model().dimension(), HIDDENEncoderBuild);
}
