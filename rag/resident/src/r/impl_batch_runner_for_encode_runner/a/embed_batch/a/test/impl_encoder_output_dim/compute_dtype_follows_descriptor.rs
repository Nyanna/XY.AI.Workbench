use crate::d::built_encoder::BuiltEncoder;
use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::transformer_model::TransformerModel;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind::Cpu;

#[test]
fn compute_dtype_follows_descriptor() {
    let mut fx = plainEncoder();
    fx.desc.compute_dtypes = ComputeDTypes {
        cpu: DTypeD::F16,
        gpu: DTypeD::F32,
    };
    let built = build_encoder(&fx.desc, Cpu).unwrap();
    assert_eq!(built.compute_dtype(), DTypeD::F16);
    assert_eq!(built.model().compute_dtype(), DTypeD::F16);
}
