use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::a::scoring::Scoring;
use crate::b::scorer_choice::ScorerChoice;
use crate::d::scope::Scope;
use crate::g::task_spec::TaskSpec;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::search_task::search_task;
#[test]
fn search_maps_params_and_vector_scorer() {
    let TaskSpec::Similarity(spec) = search_task(5).spec() else {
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
