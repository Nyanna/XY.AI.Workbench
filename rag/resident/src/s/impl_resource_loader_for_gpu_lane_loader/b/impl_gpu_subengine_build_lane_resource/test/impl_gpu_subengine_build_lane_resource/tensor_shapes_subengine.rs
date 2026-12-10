#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::hidden_subengine::HIDDENSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::intermediate_subengine::INTERMEDIATESubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::layers_subengine::LAYERSSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::max_pos_subengine::MAX_POSSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::vocab_subengine::VOCABSubengine;
use std::convert::Into;
use std::string::String;
use std::vec::Vec;

pub(crate) fn tensor_shapesSubengine() -> Vec<(String, Vec<usize>)> {
    let mut v: Vec<(String, Vec<usize>)> = vec![
        ("embeddings.word_embeddings.weight".into(), vec![VOCABSubengine, HIDDENSubengine]),
        ("embeddings.position_embeddings.weight".into(), vec![MAX_POSSubengine, HIDDENSubengine]),
        ("embeddings.token_type_embeddings.weight".into(), vec![2, HIDDENSubengine]),
        ("embeddings.LayerNorm.weight".into(), vec![HIDDENSubengine]),
        ("embeddings.LayerNorm.bias".into(), vec![HIDDENSubengine]),
    ];
    for i in 0..LAYERSSubengine {
        let dense = [
            ("attention.self.query", HIDDENSubengine, HIDDENSubengine),
            ("attention.self.key", HIDDENSubengine, HIDDENSubengine),
            ("attention.self.value", HIDDENSubengine, HIDDENSubengine),
            ("attention.output.dense", HIDDENSubengine, HIDDENSubengine),
            ("intermediate.dense", INTERMEDIATESubengine, HIDDENSubengine),
            ("output.dense", HIDDENSubengine, INTERMEDIATESubengine),
        ];
        for (part, out, inp) in dense {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![out, inp]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![out]));
        }
        for part in ["attention.output.LayerNorm", "output.LayerNorm"] {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![HIDDENSubengine]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![HIDDENSubengine]));
        }
    }
    v
}
