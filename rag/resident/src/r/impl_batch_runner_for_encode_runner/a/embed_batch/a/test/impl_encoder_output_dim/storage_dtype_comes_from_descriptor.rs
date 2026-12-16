use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind::Cpu;

#[test]
fn storage_dtype_comes_from_descriptor() {
    for dtype in [DTypeD::F16, DTypeD::BF16] {
        let mut fx = plainEncoder();
        fx.desc.storage_dtype = dtype;
        let built = build_encoder(&fx.desc, Cpu).unwrap();
        assert_eq!(built.storage_dtype(), dtype);
        assert_eq!(built.encoder().storage_dtype(), dtype);
    }
}
