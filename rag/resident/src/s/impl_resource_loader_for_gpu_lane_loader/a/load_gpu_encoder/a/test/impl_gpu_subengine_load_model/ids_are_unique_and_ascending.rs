use crate::a::resident_resolver::ResidentResolver;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::h::task_resolver::TaskResolver;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::collections::HashSet;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn ids_are_unique_and_ascending() {
    let resolver = ResidentResolver::new();
    let data = search_task(1);
    let task = task_handle(data.clone());
    let (a, _) = resolver.resolve(&task, &data);
    let (b, _) = resolver.resolve(&task, &data);
    assert!(b > a);
    let resolver = Arc::new(resolver);
    let ids: Vec<TaskId> = (0..4)
        .map(|_| {
            let resolver = Arc::clone(&resolver);
            spawn(move || {
                let data = search_task(1);
                let task = task_handle(data.clone());
                (0..50).map(|_| resolver.resolve(&task, &data).0).collect::<Vec<_>>()
            })
        })
        .collect::<Vec<_>>()
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    let unique: HashSet<TaskId> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len());
    assert!(!unique.contains(&a) && !unique.contains(&b));
}
