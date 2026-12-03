use crate::a::launch::Launch;
use crate::f::batch_runner::BatchRunner;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig::ScoreRig;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use std::result::Result::Ok;
impl ScoreRig {
    /// Runs `steps` as one batch on a GPU lane to completion.
    pub(crate) fn run_scoring(&self, steps: Vec<ResidentStep>) {
        let (_backend, mut lane) = gpu_lane();
        let tasks: Vec<_> = steps
            .iter()
            .map(|step| step.step.node.task.clone())
            .collect();
        let mut batch = exec_batch(steps, None);
        let launched = self.runner.run(&mut lane, &mut batch);
        let results: Vec<_> = tasks.iter().map(|task| task.result()).collect();
        assert_eq!(launched, Launch::Pending, "{results:?}");
        lane.record_event().unwrap().wait().unwrap();
        self.runner.collect(&mut lane, batch, Ok(()));
    }
}
