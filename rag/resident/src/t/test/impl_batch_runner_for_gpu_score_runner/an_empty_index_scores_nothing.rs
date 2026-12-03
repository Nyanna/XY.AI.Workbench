use crate::a::d_type::DType;
use crate::a::launch::Launch;
use crate::a::scoring::Scoring;
use crate::f::batch_runner::BatchRunner;
use crate::t::device_class::DeviceClass;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::scored_hits_of::scored_hits_of;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig_fn::score_rig;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::similarity_step_of::similarity_step_of;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use std::fs;

#[test]
fn an_empty_index_scores_nothing() {
    let rig = score_rig("gpu-score-empty", 0, DType::F16);
    let (step, task) = similarity_step_of(Scoring::Cosine, &vec![0.5; 384], 1);
    let (_backend, mut lane) = gpu_lane();
    let mut batch = exec_batch(vec![step], None);
    assert_eq!(rig.runner.run(&mut lane, &mut batch), Launch::Finished);
    let result = scored_hits_of(&task);
    assert_eq!((result.scored_count, result.dropped_count, result.hits.len()), (0, 0, 0));
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::Similarity, 1)]
    );
    assert_eq!(*rig.runner.in_flight.lock().unwrap(), 0);
    let _ = fs::remove_dir_all(&rig.dir);
}
