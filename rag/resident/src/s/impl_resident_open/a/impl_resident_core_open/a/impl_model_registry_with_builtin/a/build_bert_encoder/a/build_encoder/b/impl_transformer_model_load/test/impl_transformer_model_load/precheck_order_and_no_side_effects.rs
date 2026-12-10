use crate::c::access_region::AccessRegion;
use crate::e::completion_event::CompletionEvent;
use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::b::layout::Layout;
use crate::a::layout_error::LayoutError;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::batch_encoder::batchEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::lane_encoder::laneEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_model::load_model;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::oneshot::oneshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::read_all::read_all;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::region_encoder::regionEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Err;
use std::sync::mpsc::TryRecvError;
use std::vec::Vec;

#[test]
fn precheck_order_and_no_side_effects() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Pooling::Mean, Normalization::L2, DType::F32)
        .unwrap();
    let lane = laneEncoder();
    let good_in = batchEncoder(&[1; 4], &[1; 4], 2, 2);
    let good_out = tensorEncoder(&[2, HIDDENEncoder], DType::F32);
    let cases: Vec<(TensorRef, TensorRef, &str, &str, &str)> = vec![
        (tensorEncoder(& [2, 2, 3], DType::U32), tensorEncoder(& [2, HIDDENEncoder], DType::U8), "input",
         "[2, 2, 2]", "[2, 2, 3]"), (tensorEncoder(& [2, 2, 2], DType::F32), tensorEncoder(& [3,
            HIDDENEncoder], DType::F32), "input", "U32", "F32"), (good_in.clone(), tensorEncoder(& [3,
            HIDDENEncoder], DType::U8), "output", "[2, 16]", "[3, 16]"), (good_in.clone(), tensorEncoder(&
        [2, HIDDENEncoder], DType::F16), "output", "F32", "F16"),
    ];
    for (i, o, what, exp, act) in cases {
        let (tx, rx) = oneshot();
        match enc.encode_async(&lane, &i, &o, 2, 2, vec![tx]) {
            Err(EncoderError::Incompatible { what: w, expected, actual }) => {
                assert_eq!((w, expected.as_str(), actual.as_str()), (what, exp, act));
            }
            other => panic!("unexpected {:?}", other.map(| _ | ())),
        }
        assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
    }
    let layout = Layout::new(vec![2, 2, 2], vec![32, 8, 4], DType::U32).unwrap();
    let strided = TensorRef::new(regionEncoder(128), layout).unwrap();
    match enc.encode_async(&lane, &strided, &good_out, 2, 2, vec![]) {
        Err(EncoderError::Incompatible { what, expected, actual }) => {
            assert_eq!(what, "input");
            assert_eq!(expected, "contiguous");
            assert!(actual.contains("[32, 8, 4]"));
        }
        other => panic!("unexpected {:?}", other.map(| _ | ())),
    }
    assert!(read_all(& good_out).iter().all(| b | * b == 0));
}
