use crate::e::completion_event::CompletionEvent;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::a::normalization::Normalization;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::batch_encoder::batchEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::lane_encoder::laneEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::load_model::load_model;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::oneshot;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::tensor_encoder::tensorEncoder;
use crate::a::pooling::Pooling::Mean;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn empty_batches_are_accepted() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Mean, Normalization::L2, DTypeD::F32)
        .unwrap();
    for (rows, seq) in [(0usize, 3usize), (2, 0), (0, 0)] {
        let input = batchEncoder(&[], &[], rows, seq);
        let output = tensorEncoder(&[rows, HIDDENEncoder], DTypeD::F32);
        let (tx, rx) = oneshot();
        let done = enc
            .encode_async(&laneEncoder(), &input, &output, rows, seq, vec![tx])
            .unwrap();
        let waited = done.wait();
        let sent = rx.try_recv();
        if rows == 0 {
            assert_eq!(waited, Ok(()));
            assert_eq!(sent, Ok(Ok(())));
        } else {
            assert_eq!(sent.is_ok(), true);
        }
    }
}
