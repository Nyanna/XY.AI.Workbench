use crate::a::device_kind::DeviceKind;
use crate::a::index_id::IndexId;
use crate::a::operation_kind::OperationKind;
use crate::a::scoring::Scoring;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::device_class::DeviceClass;
use crate::t::encode_vector::encode_vector;
use crate::t::index_store::IndexStore;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::score_runner::ScoreRunner;
use std::fs;
use std::sync::Arc;
use crate::a::precision::Precision;
use std::default::Default;
#[test]
fn similarity_ranks_every_candidate() {
    let dir = scratch_dir("score-runner-similarity");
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
    let search = |scoring| ResidentTask::Search {
        query: query.clone(),
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k: 1,
        scoring,
        precision: Precision::default(),
    };
    let input = || ChainInput::Data(StepOutput::Ram(RamData::Floats(query.clone())));
    let (dot, dot_task) = single_step(
        &search(Scoring::DotProduct),
        TaskId(1),
        OperationKind::Similarity,
        input(),
    );
    let (cosine, cosine_task) = single_step(
        &search(Scoring::Cosine),
        TaskId(2),
        OperationKind::Similarity,
        input(),
    );
    let (short, short_task) = single_step(
        &search(Scoring::Cosine),
        TaskId(3),
        OperationKind::Similarity,
        ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0; 3]))),
    );
    let (wrong, wrong_task) = single_step(
        &search(Scoring::Cosine),
        TaskId(4),
        OperationKind::Similarity,
        ChainInput::Data(StepOutput::Ram(RamData::Floats(query.clone()))),
    );
    let mut wrong = wrong;
    wrong.step.node.operation.config.scorer = Some("Manhattan".into());
    let runner = ScoreRunner {
        store: Arc::clone(&store),
        closer: test_closer(),
    };
    runner.run(&mut test_lane(), &mut exec_batch(vec![dot, cosine, short, wrong], None));
    for task in [&dot_task, &cosine_task] {
        let Ok(RamData::HitList(hits)) = task_output(task) else {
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
        OperationKind::Similarity, device : DeviceKind::Cpu, .. }))
    );
    assert_eq!(
        runner.closer.counters.snapshot().ops, vec![(DeviceClass::Cpu,
        OpClass::Similarity, 2)]
    );
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
