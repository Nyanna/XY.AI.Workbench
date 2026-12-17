use crate::a::d_type_d::DTypeD;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::seq_encoder::SEQEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::write_model_encoder::write_modelEncoder;
use crate::a::device_kind::DeviceKind::Cpu;
use std::sync::Arc;

pub(crate) fn load_model() -> (TestDirEncoder, Arc<TransformerModel>) {
    let dir = TestDirEncoder::new();
    write_modelEncoder(&dir.0);
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENEncoder;
    desc.max_seq_len = SEQEncoder;
    let model = TransformerModel::load(&desc, Cpu).unwrap();
    (dir, Arc::new(model))
}
