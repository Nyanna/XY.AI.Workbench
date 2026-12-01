#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::gpu_run::GpuRun;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::build_gpu_run::build_gpu_run;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::ToString;

pub(crate) fn gpu_run(dim: u32, tag: &str) -> Option<GpuRun> {
    let run = build_gpu_run(dim, tag);
    match &run {
        Some(r) => std::fs::write(r.dir.join("dim"), dim.to_string()).unwrap(),
        None => eprintln!("skipped: nvcc not found"),
    }
    run
}
