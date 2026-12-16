use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::c::resident_task::ResidentTask;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::g::task_spec::TaskSpec::Similarity;
use std::convert::Into;

#[test]
fn search_maps_params_and_vector_scorer() {
    let Similarity(spec) = search_task(5).spec() else {
        panic!("search must resolve to a similarity spec");
    };
    assert_eq!(spec.params.index, IndexId("docs".into()));
    assert_eq!(spec.params.top_k, 5);
    assert_eq!(spec.params.scope, Scope::All);
    assert_eq!(spec.params.scoring, Scoring::DotProduct);
    assert_eq!(spec.params.precision, Precision::new(64));
    assert_eq!(spec.model, e5_model());
    assert_eq!(spec.scorer, ScorerChoice::Vector(Scoring::DotProduct));
}
