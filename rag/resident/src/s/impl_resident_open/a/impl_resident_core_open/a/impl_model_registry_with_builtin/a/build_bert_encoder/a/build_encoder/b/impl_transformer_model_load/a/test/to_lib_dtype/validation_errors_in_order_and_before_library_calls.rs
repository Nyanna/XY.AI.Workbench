#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_ops::CpuOps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::dim_max::DIMMax;
use crate::e::doc_segment::DocSegment;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use crate::a::hit_topk::HitTopk;
use crate::a::lib_tensor::LibTensor;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::d::segment_desc::SegmentDesc;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max_fn::fixtureMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::queries::queries;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::tiled::tiled;
use candle_core::Device;
use candle_core::Tensor;
use std::clone::Clone;
use std::default::Default;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn validation_errors_in_order_and_before_library_calls() {
    let f = fixtureMax(&[3, 3, 3, 3]);
    let (q0, _, _) = queries();
    let bad_q: Vec<f32> = vec![0.0; DIMMax + 1];
    let ok: Vec<&[f32]> = vec![& q0];
    let bad: Vec<&[f32]> = vec![& q0, & bad_q];
    let ops = Arc::new(CpuOps::default());
    let op = tiled(&ops, 2);
    let mut r = f.req(f.variable(), 0..99, &bad, 3);
    r.dim = 0;
    assert_eq!(op.top_k(& r), Err(MaxSimError::InvalidDim));
    let r = f.req(f.fixed(48), 0..99, &bad, 3);
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Source(_))));
    let mut short = f.fixed(48);
    short.entries = 2;
    let r = f.req(short, 0..3, &ok, 3);
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Source(_))));
    let r = f.req(f.fixed(48), 0..4, &bad, 3);
    assert_eq!(
        op.top_k(& r), Err(MaxSimError::Shape { what : "query", index : 1, len : 5, dim :
        DIMMax
        })
    );
    let r = f.req(f.fixed(50), 0..4, &ok, 3);
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Shape { what : "stride", .. })));
    let r = f.req(f.fixed(96), 0..4, &ok, 3);
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Mismatch(_))));
    let mut offsets = f.offsets.clone();
    offsets[1] = 5;
    let mut r = f.req(f.variable(), 0..2, &ok, 3);
    r.docs.offsets = &offsets;
    assert!(
        matches!(op.top_k(& r), Err(MaxSimError::Shape { what : "offset", index : 1, ..
        }))
    );
    let mut r = f.req(f.variable(), 0..2, &ok, 3);
    r.docs.offsets = &f.offsets[..2];
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Mismatch(_))));
    let f16 = LibTensor::from_lib(
        f.tensor.lib().to_dtype(candle_core::DType::F16).unwrap(),
    );
    let mut r = f.req(f.fixed(48), 0..4, &ok, 3);
    r.docs.tokens = &f16;
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Mismatch(_))));
    let three = LibTensor::from_lib(
        Tensor::zeros((4, 3), candle_core::DType::F32, &Device::Cpu).unwrap(),
    );
    let mut r = f.req(f.fixed(48), 0..4, &ok, 3);
    r.docs.tokens = &three;
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Mismatch(_))));
    let cube = LibTensor::from_lib(
        Tensor::zeros((2, 2, DIMMax), candle_core::DType::F32, &Device::Cpu).unwrap(),
    );
    let mut r = f.req(f.fixed(48), 0..4, &ok, 3);
    r.docs.tokens = &cube;
    assert!(matches!(op.top_k(& r), Err(MaxSimError::Mismatch(_))));
    assert_eq!(ops.matmuls.load(Ordering::SeqCst), 0);
}
