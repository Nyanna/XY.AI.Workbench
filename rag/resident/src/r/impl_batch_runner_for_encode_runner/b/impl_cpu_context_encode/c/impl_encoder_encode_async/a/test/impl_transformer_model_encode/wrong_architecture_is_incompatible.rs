use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn wrong_architecture_is_incompatible() {
    let mut fx = fixtureTransformer();
    fx.desc.architecture = "roberta".to_string();
    match TransformerModel::load(&fx.desc, DeviceClass::Cpu) {
        Err(TransformerError::Incompatible { reason }) => {
            assert!(reason.contains("roberta"))
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
}
