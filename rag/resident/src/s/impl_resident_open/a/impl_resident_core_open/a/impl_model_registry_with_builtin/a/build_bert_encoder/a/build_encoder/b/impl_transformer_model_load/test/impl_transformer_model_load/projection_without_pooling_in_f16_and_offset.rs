use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::e::completion_event::CompletionEvent;
use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::b::layout::Layout;
use crate::a::normalization::Normalization;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::out::OUT;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::pool_norm_output::PoolNormOutput;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::batch_encoder::batchEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::lane_encoder::laneEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_model::load_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::projection_fn::projection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::read_all::read_all;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::region_encoder::regionEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::sample_encoder::sampleEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::to_storage_bytes::to_storage_bytes::to_storage_bytes;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn projection_without_pooling_in_f16_and_offset() {
    let (_d, model) = load_model();
    let proj = projection();
    let enc = Encoder::new(
            model.clone(),
            Some(proj.clone()),
            Pooling::PerToken,
            Normalization::None,
            DType::F16,
        )
        .unwrap();
    let (rows, seq) = (2, 4);
    let (ids, mask) = sampleEncoder(rows, seq);
    let input = batchEncoder(&ids, &mask, rows, seq);
    let layout = Layout::contiguous(&[rows, seq, OUT], DType::F16);
    let offset = 8;
    let output = TensorRef::with_offset(
        regionEncoder(offset + layout.byte_len() + 8),
        layout,
        offset,
        )
        .unwrap();
    let done = enc.encode_async(&laneEncoder(), &input, &output, rows, seq, vec![]).unwrap();
    done.wait().unwrap();
    let hidden = model.encode(&ids, &mask, rows, seq).unwrap();
    let tokens: Vec<Vec<f32>> = hidden.chunks(HIDDENEncoder).map(<[f32]>::to_vec).collect();
    let projected: Vec<f32> = proj
        .apply(&tokens)
        .unwrap()
        .into_iter()
        .flatten()
        .collect();
    let mask8: Vec<u8> = mask.iter().map(|&m| m as u8).collect();
    let pooled = PoolNorm::new(Pooling::PerToken, Normalization::None, OUT)
        .unwrap()
        .apply(&projected, &mask8, rows, seq)
        .unwrap();
    let expected = to_storage_bytes(&pooled.vectors, DType::F16).unwrap();
    assert_eq!(read_all(& output), expected);
    let mut head = [0xFFu8; 8];
    output.region().read(0, &mut head).unwrap();
    assert_eq!(head, [0u8; 8]);
}
