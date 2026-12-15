use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::inputs_transformer::inputsTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_cpu::load_cpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_diff_transformer::max_diffTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::transformer_error::TransformerError::Load;

#[test]
    fn gpu_matches_cpuTransformer() {
        let fx = fixtureTransformer();
        let gpu = match TransformerModel::load(&fx.desc, GpuKind) {
            Ok(m) => m,
            Err(Load { .. }) => return,
            Err(e) => panic!("unexpected: {e}"),
        };
        assert_eq!(gpu.device(), DeviceHandle::GpuHandle(0));
        let cpu = load_cpu(&fx);
        let (rows, seq) = (2, 6);
        let (ids, mut mask) = inputsTransformer(rows, seq);
        mask[5] = 0;
        let a = gpu.encode(&ids, &mask, rows, seq).unwrap();
        let b = cpu.encode(&ids, &mask, rows, seq).unwrap();
        assert_eq!(a.len(), b.len());
        assert!(max_diffTransformer(& a, & b) < 1e-3);
    }
