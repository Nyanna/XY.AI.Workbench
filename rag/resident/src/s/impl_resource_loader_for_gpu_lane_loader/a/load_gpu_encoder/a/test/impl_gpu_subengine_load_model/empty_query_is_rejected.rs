use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::c::resident_task::ResidentTask::Search;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn empty_query_is_rejected() {
    assert_eq!(search_task(3).validate(), Ok(()));
    let mut task = search_task(3);
    if let Search { query, .. } = &mut task {
        query.clear();
    }
    assert!(matches!(task.validate(), Err(ResidentTaskError::Contract(_))));
}
