use crate::a::index_id::IndexId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::resident_resolver::ResidentResolver;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::h::task_resolver::TaskResolver;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use crate::g::task_spec::TaskSpec::Embedding;
use crate::g::task_spec::TaskSpec::Similarity;
use std::clone::Clone;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn resolve_returns_the_task_spec() {
    let resolver = ResidentResolver::new();
    let embed = embed_task(&["a"], Some(write_request(1)));
    let (_, spec) = resolver.resolve(&task_handle(embed.clone()), &embed);
    let Embedding { target_index, .. } = spec else {
        panic!("expected an embedding spec");
    };
    assert_eq!(target_index.map(|i| i.0), Some("docs".to_string()));
    let search = search_task(2);
    let (_, spec) = resolver.resolve(&task_handle(search.clone()), &search);
    let Similarity(similarity) = spec else {
        panic!("expected a similarity spec");
    };
    assert_eq!(similarity.params.top_k, 2);
}
