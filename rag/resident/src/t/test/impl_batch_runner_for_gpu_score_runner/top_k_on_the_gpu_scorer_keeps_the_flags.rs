use crate::a::entry_id::EntryId;
use crate::a::launch::Launch;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::b::hit_result::HitResult;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::device_class::DeviceClass;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig_fn::score_rig;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::a::d_type::DType;
use std::fs;

fn hit(id: u64, score: f32, stale: bool) -> HitResult {
    HitResult { id: EntryId(id), score, stale }
}

#[test]
fn top_k_on_the_gpu_scorer_keeps_the_flags() {
    let rig = score_rig("gpu-score-top-k", 3, DType::F16);
    let scored = ScoredHitResult {
        scored_count: 5,
        dropped_count: 2,
        hits: vec![hit(4, 0.1, true), hit(1, 0.9, false), hit(3, 0.7, true), hit(2, 0.8, false)],
    };
    let plain = vec![(EntryId(4), 0.1), (EntryId(1), 0.9), (EntryId(3), 0.7)];
    let (flagged, flagged_task) = single_step(
        &search_task(3),
        TaskId(1),
        OperationKind::TopK,
        ChainInput::Data(StepOutput::Ram(RamData::ScoredHitResult(scored))),
    );
    let (listed, listed_task) = single_step(
        &search_task(2),
        TaskId(2),
        OperationKind::TopK,
        ChainInput::Data(StepOutput::Ram(RamData::HitList(plain))),
    );
    let (_backend, mut lane) = gpu_lane();
    let mut batch = exec_batch(vec![flagged, listed], None);
    assert_eq!(rig.runner.run(&mut lane, &mut batch), Launch::Finished);
    let Ok(RamData::ScoredHitResult(kept)) = task_output(&flagged_task) else {
        panic!("TopK of a scored hit result stays a scored hit result");
    };
    assert_eq!((kept.scored_count, kept.dropped_count), (5, 2));
    let kept: Vec<_> = kept.hits.iter().map(|h| (h.id, h.score, h.stale)).collect();
    assert_eq!(
        kept,
        vec![(EntryId(1), 0.9, false), (EntryId(2), 0.8, false), (EntryId(3), 0.7, true)]
    );
    assert_eq!(
        task_output(&listed_task),
        Ok(RamData::HitList(vec![(EntryId(1), 0.9), (EntryId(3), 0.7)]))
    );
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::TopK, 2)]
    );
    let _ = fs::remove_dir_all(&rig.dir);
}
