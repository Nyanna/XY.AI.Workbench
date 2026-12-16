use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::intermediate_encoder::INTERMEDIATEEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::layers_encoder::LAYERSEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::max_pos_encoder::MAX_POSEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::vocab_encoder::VOCABEncoder;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn tensor_shapesEncoder() -> Vec<(String, Vec<usize>)> {
    let mut v = vec![
        ("embeddings.word_embeddings.weight".to_string(), vec![VOCABEncoder, HIDDENEncoder]),
        ("embeddings.position_embeddings.weight".to_string(), vec![MAX_POSEncoder, HIDDENEncoder]),
        ("embeddings.token_type_embeddings.weight".to_string(), vec![2, HIDDENEncoder]),
        ("embeddings.LayerNorm.weight".to_string(), vec![HIDDENEncoder]),
        ("embeddings.LayerNorm.bias".to_string(), vec![HIDDENEncoder]),
    ];
    for i in 0..LAYERSEncoder {
        let dense = [
            ("attention.self.query", HIDDENEncoder, HIDDENEncoder),
            ("attention.self.key", HIDDENEncoder, HIDDENEncoder),
            ("attention.self.value", HIDDENEncoder, HIDDENEncoder),
            ("attention.output.dense", HIDDENEncoder, HIDDENEncoder),
            ("intermediate.dense", INTERMEDIATEEncoder, HIDDENEncoder),
            ("output.dense", HIDDENEncoder, INTERMEDIATEEncoder),
        ];
        for (part, out, inp) in dense {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![out, inp]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![out]));
        }
        for part in ["attention.output.LayerNorm", "output.LayerNorm"] {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![HIDDENEncoder]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![HIDDENEncoder]));
        }
    }
    v
}
