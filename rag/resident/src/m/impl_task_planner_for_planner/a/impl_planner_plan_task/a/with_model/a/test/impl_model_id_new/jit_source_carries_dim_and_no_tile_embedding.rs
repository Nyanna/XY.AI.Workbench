use crate::b::compile_request::CompileRequest;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::captured_source::captured_source;

#[test]
fn jit_source_carries_dim_and_no_tileEmbedding() {
    let req = captured_source(384);
    assert!(req.source.contains("#define DIM 384"));
    assert!(! req.source.contains("#define TILE"));
    assert!(req.source.contains("typedef float T;"));
    assert!(req.source.contains("embedding_write"));
}
