use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::a::device_kind::DeviceKind as DeviceClass;

pub(crate) fn load_cpu(fx: &FixtureTransformer) -> TransformerModel {
    TransformerModel::load(&fx.desc, DeviceClass::Cpu).unwrap()
}
