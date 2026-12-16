use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result::Err;

#[test]
fn unreadable_config_is_a_load_error() {
    let mut fx = fixtureTransformer();
    fx.desc.config_path = fx.desc.config_path.with_file_name("missing.json");
    match TransformerModel::load(&fx.desc, DeviceClass::Cpu) {
        Err(TransformerError::Load { reason }) => {
            assert!(reason.contains("missing.json"))
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
}
