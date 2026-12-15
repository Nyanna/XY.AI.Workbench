use crate::c::capability_set::CapabilitySet;
use crate::a::embedding_mode::EmbeddingMode;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use std::sync::Arc;
use std::thread::spawn;

#[test]
fn concurrent_calls_agreeExpander() {
    let spec = Arc::new(embedding(Passage, Some("idx")));
    let models = Arc::new(models());
    let caps = Arc::new(CapabilitySet::new());
    let expected = expand(&spec, &models, &caps, None).unwrap();
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let (spec, models, caps) = (spec.clone(), models.clone(), caps.clone());
            spawn(move || expand(&spec, &models, &caps, None).unwrap())
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap(), expected);
    }
}
