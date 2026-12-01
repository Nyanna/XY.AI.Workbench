#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::gpu_run::GpuRun;

impl GpuRun {
    pub(crate) fn dim_of(&self, _len: usize) -> usize {
        std::fs::read_to_string(self.dir.join("dim")).unwrap().trim().parse().unwrap()
    }
}
