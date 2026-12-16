use crate::a::device_handle::DeviceHandle;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::inputs_transformer::inputsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::load_cpu::load_cpu;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::max_diff_transformer::max_diffTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
    fn gpu_matches_cpuTransformer() {
        let fx = fixtureTransformer();
        let gpu = match TransformerModel::load(&fx.desc, DeviceClass::Gpu) {
            Ok(m) => m,
            Err(TransformerError::Load { .. }) => return,
            Err(e) => panic!("unexpected: {e}"),
        };
        assert_eq!(gpu.device(), DeviceHandle::Gpu(0));
        let cpu = load_cpu(&fx);
        let (rows, seq) = (2, 6);
        let (ids, mut mask) = inputsTransformer(rows, seq);
        mask[5] = 0;
        let a = gpu.encode(&ids, &mask, rows, seq).unwrap();
        let b = cpu.encode(&ids, &mask, rows, seq).unwrap();
        assert_eq!(a.len(), b.len());
        assert!(max_diffTransformer(& a, & b) < 1e-3);
    }
