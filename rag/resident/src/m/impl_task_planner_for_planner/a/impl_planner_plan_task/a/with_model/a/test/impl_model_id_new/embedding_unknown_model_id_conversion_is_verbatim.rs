use crate::c::capability_set::CapabilitySet;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::a::model_id::ModelId;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::descriptor_expander::descriptorExpander;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::a::precision::Precision as EmbeddingPrecision;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn embedding_unknown_model_id_conversion_is_verbatim() {
    let mut map = ModelDescriptors::new();
    map.insert("org/Model-1".to_string(), descriptorExpander());
    let spec = TaskSpec::Embedding {
        task: EmbeddingTask::new(
            "hello".to_string(),
            ModelId::new("org/Model-1"),
            EmbeddingMode::Query,
            EmbeddingPrecision::F32,
        ),
        target_index: None,
    };
    let ops = expand(&spec, &map, &CapabilitySet::new(), None).unwrap();
    assert!(
        ops.iter().all(| o | o.resource().model().map(ModelId::as_str) ==
        Some("org/Model-1"))
    );
}
