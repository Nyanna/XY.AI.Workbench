use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::seq_encoder::SEQEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::write_model_encoder::write_modelEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::sync::Arc;

pub(crate) fn load_model() -> (TestDirEncoder, Arc<TransformerModel>) {
    let dir = TestDirEncoder::new();
    write_modelEncoder(&dir.0);
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DType::F32);
    desc.dimension = HIDDENEncoder;
    desc.max_seq_len = SEQEncoder;
    let model = TransformerModel::load(&desc, DeviceClass::Cpu).unwrap();
    (dir, Arc::new(model))
}
