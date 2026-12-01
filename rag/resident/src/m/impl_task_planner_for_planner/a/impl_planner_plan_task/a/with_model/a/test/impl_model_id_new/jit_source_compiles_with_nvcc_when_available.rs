use crate::b::compile_request::CompileRequest;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::captured_source::captured_source;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::find_nvcc_embedding::find_nvccEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::scratch_dir::scratch_dir;
use std::option::Option::Some;
use std::string::String;

#[test]
fn jit_source_compiles_with_nvcc_when_available() {
    let Some(nvcc) = find_nvccEmbedding() else {
        eprintln!("skipped: nvcc not found");
        return;
    };
    let dir = scratch_dir("ptx");
    for dim in [1u32, 33, 384] {
        let req = captured_source(dim);
        let src = dir.join(format!("write_{dim}.cu"));
        std::fs::write(&src, &req.source).unwrap();
        let out = std::process::Command::new(&nvcc)
            .arg("-ptx")
            .arg(format!("-arch={}", req.arch))
            .arg("-o")
            .arg(dir.join("out.ptx"))
            .arg(&src)
            .output()
            .unwrap();
        assert!(
            out.status.success(), "nvcc failed: {}", String::from_utf8_lossy(& out
            .stderr)
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
