use crate::e::completion_event::CompletionEvent;
use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::pool_norm_output::PoolNormOutput;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::batch_encoder::batchEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::f32s::f32s;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::lane_encoder::laneEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_model::load_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_diff_encoder::max_diffEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::oneshot::oneshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::read_all::read_all;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::sample_encoder::sampleEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn mean_pooling_matches_reference() {
    let (_d, model) = load_model();
    let enc = Encoder::new(
            model.clone(),
            None,
            Pooling::Mean,
            Normalization::L2,
            DType::F32,
        )
        .unwrap();
    let (rows, seq) = (3, 5);
    let (ids, mask) = sampleEncoder(rows, seq);
    let input = batchEncoder(&ids, &mask, rows, seq);
    let output = tensorEncoder(&[rows, HIDDENEncoder], DType::F32);
    let (tx, rx) = oneshot();
    let (tx2, rx2) = oneshot();
    let done = enc
        .encode_async(&laneEncoder(), &input, &output, rows, seq, vec![tx, tx2])
        .unwrap();
    done.wait().unwrap();
    assert_eq!(done.is_complete(), Ok(true));
    assert_eq!(rx.try_recv(), Ok(Ok(())));
    assert_eq!(rx2.try_recv(), Ok(Ok(())));
    assert_eq!(done.wait(), Ok(()));
    let hidden = model.encode(&ids, &mask, rows, seq).unwrap();
    let mask8: Vec<u8> = mask.iter().map(|&m| m as u8).collect();
    let reference = PoolNorm::new(Pooling::Mean, Normalization::L2, HIDDENEncoder)
        .unwrap()
        .apply(&hidden, &mask8, rows, seq)
        .unwrap();
    let got = f32s(&read_all(&output));
    assert!(max_diffEncoder(& got, & reference.vectors) < 1e-6);
}
