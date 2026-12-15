use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::exec_batch::ExecBatch;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::a::precision::Precision;
use crate::d::ram_data::RamData;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::o::score_runner::ScoreRunner;
use crate::a::scoring::Scoring;
use crate::a::stamp::Stamp;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::basis_vector::basis_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_lane::test_lane;
use std::clone::Clone;
use std::convert::Into;
use std::default::Default;
use std::fs;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Fn;
use std::ops::Index;
use std::ops::IndexMut;
use std::ops::Sub;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::DotProduct;
use crate::c::resident_task::ResidentTask::Search;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;
use std::fs::remove_dir_all;

#[test]
fn similarity_ranks_every_candidate() {
    let dir = scratch_dirScratchDir("score-runner-similarity");
    let descriptor = e5_descriptor();
    let store = Arc::new(IndexStore::open(&dir, "docs", &descriptor).unwrap());
    let mut ids = Vec::new();
    for axis in 0..3 {
        let (id, meta) = chunk_meta_for(axis as u32);
        let vector = encode_vector(descriptor.storage_dtype, &basis_vector(384, axis))
            .unwrap();
        store.upsert(id, &vector, &meta).unwrap();
        ids.push(id);
    }
    let mut query = vec![0.0; 384];
    query[0] = 0.6;
    query[1] = 0.8;
    let search = |scoring| Search {
        query: query.clone(),
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k: 1,
        scoring,
        precision: Precision::default(),
    };
    let input = || Data(Ram(Floats(query.clone())));
    let (dot, dot_task) = single_step(
        &search(DotProduct),
        TaskId(1),
        Similarity,
        input(),
    );
    let (cosine, cosine_task) = single_step(
        &search(Cosine),
        TaskId(2),
        Similarity,
        input(),
    );
    let (short, short_task) = single_step(
        &search(Cosine),
        TaskId(3),
        Similarity,
        Data(Ram(Floats(vec![1.0; 3]))),
    );
    let (wrong, wrong_task) = single_step(
        &search(Cosine),
        TaskId(4),
        Similarity,
        Data(Ram(Floats(query.clone()))),
    );
    let mut wrong = wrong;
    wrong.step.node.operation.config.scorer = Some("Manhattan".into());
    let runner = ScoreRunner {
        store: Arc::clone(&store),
        closer: test_closer(),
    };
    runner.run(&mut test_lane(), &mut exec_batch(vec![dot, cosine, short, wrong], None));
    for task in [&dot_task, &cosine_task] {
        let Ok(HitList(hits)) = task_output(task) else {
            panic!("similarity must succeed");
        };
        let ranked: Vec<_> = hits.iter().map(|(id, _)| *id).collect();
        assert_eq!(ranked, vec![ids[1], ids[0], ids[2]]);
        let scores: Vec<f32> = hits.iter().map(|(_, score)| *score).collect();
        for (score, expected) in scores.iter().zip([0.8, 0.6, 0.0]) {
            assert!((score - expected).abs() < 1e-6, "{scores:?}");
        }
    }
    assert!(matches!(task_output(& short_task), Err(ResidentTaskError::Contract(_))));
    assert!(
        matches!(task_output(& wrong_task), Err(ResidentTaskError::Op { kind :
        OperationKind::Similarity, device : DeviceKind::CpuKind, .. }))
    );
    assert_eq!(
        runner.closer.counters.snapshot().ops, vec![(DeviceClass::Cpu,
        OpClass::Similarity, 2)]
    );
    drop(store);
    let _ = remove_dir_all(&dir);
}
