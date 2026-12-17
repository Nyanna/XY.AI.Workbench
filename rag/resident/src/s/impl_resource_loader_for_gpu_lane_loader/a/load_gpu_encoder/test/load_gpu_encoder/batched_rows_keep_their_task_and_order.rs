use crate::j::cpu_subengine::CpuSubengine;
use crate::o::encode_runner::EncodeRunner;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_subengine::e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::embed_rows::embed_rows;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::test_closer::test_closer;
use crate::d::ram_data::RamData::Floats;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Mul;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn batched_rows_keep_their_task_and_order() {
    let long = "passage: Rust is a systems programming language focused on safety and speed.";
    let first: &[&str] = &[long, "passage: Hallo"];
    let second: &[&str] = &["passage: Bananen sind gelb."];
    let sub = e5_subengine();
    let runner = EncodeRunner {
        sub: Arc::clone(&sub),
        closer: test_closer(),
        dimension: 384,
        profiles: None,
    };
    let batched = embed_rows(&runner, &sub, &[first, second]);
    let alone: Vec<Vec<f32>> = [long, "passage: Hallo", "passage: Bananen sind gelb."]
        .iter()
        .map(|text| match &embed_rows(&runner, &sub, &[&[text]])[0] {
            Ok(Floats(row)) => row.clone(),
            other => panic!("embedding must succeed: {other:?}"),
        })
        .collect();
    let Ok(Floats(first_rows)) = &batched[0] else {
        panic!("embedding must succeed: {:?}", batched[0]);
    };
    let Ok(Floats(second_rows)) = &batched[1] else {
        panic!("embedding must succeed: {:?}", batched[1]);
    };
    assert_eq!(first_rows.len(), 2 * 384);
    assert_eq!(second_rows.len(), 384);
    let rows: Vec<&[f32]> = first_rows
        .chunks(384)
        .chain(second_rows.chunks(384))
        .collect();
    for (row, expected) in rows.iter().zip(&alone) {
        let dot: f32 = row.iter().zip(expected).map(|(a, b)| a * b).sum();
        assert!(dot > 0.999, "batched row differs from the single embedding: {dot}");
    }
    let cross: f32 = rows[0].iter().zip(&alone[1]).map(|(a, b)| a * b).sum();
    assert!(cross < 0.99, "different texts must not share a row: {cross}");
}
