use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::intermediate_encoder_build::INTERMEDIATEEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::layers_encoder_build::LAYERSEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::max_pos_encoder_build::MAX_POSEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::vocab_encoder_build::VOCABEncoderBuild;
use std::convert::Into;
use std::string::String;
use std::vec::Vec;

pub(crate) fn tensor_shapesEncoderBuild() -> Vec<(String, Vec<usize>)> {
    let mut v: Vec<(String, Vec<usize>)> = vec![
        ("embeddings.word_embeddings.weight".into(), vec![VOCABEncoderBuild, HIDDENEncoderBuild]),
        ("embeddings.position_embeddings.weight".into(), vec![MAX_POSEncoderBuild, HIDDENEncoderBuild]),
        ("embeddings.token_type_embeddings.weight".into(), vec![2, HIDDENEncoderBuild]),
        ("embeddings.LayerNorm.weight".into(), vec![HIDDENEncoderBuild]),
        ("embeddings.LayerNorm.bias".into(), vec![HIDDENEncoderBuild]),
    ];
    for i in 0..LAYERSEncoderBuild {
        let dense = [
            ("attention.self.query", HIDDENEncoderBuild, HIDDENEncoderBuild),
            ("attention.self.key", HIDDENEncoderBuild, HIDDENEncoderBuild),
            ("attention.self.value", HIDDENEncoderBuild, HIDDENEncoderBuild),
            ("attention.output.dense", HIDDENEncoderBuild, HIDDENEncoderBuild),
            ("intermediate.dense", INTERMEDIATEEncoderBuild, HIDDENEncoderBuild),
            ("output.dense", HIDDENEncoderBuild, INTERMEDIATEEncoderBuild),
        ];
        for (part, out, inp) in dense {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![out, inp]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![out]));
        }
        for part in ["attention.output.LayerNorm", "output.LayerNorm"] {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![HIDDENEncoderBuild]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![HIDDENEncoderBuild]));
        }
    }
    v
}
