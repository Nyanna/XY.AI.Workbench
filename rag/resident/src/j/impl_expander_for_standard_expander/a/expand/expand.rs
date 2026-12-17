use crate::c::capability_set::CapabilitySet;
use crate::d::embedding_task::EmbeddingTask;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::h::planned_operation::PlannedOperation;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::b::expand_embedding::expand_embedding::expand_embedding;
use crate::j::impl_expander_for_standard_expander::a::expand::b::expand_similarity::expand_similarity::expand_similarity;
use crate::b::expand_error_expander::ExpandErrorExpander::ForeignTaskKind;
use crate::g::task_spec::TaskSpec::Embedding;
use crate::g::task_spec::TaskSpec::Other;
use crate::g::task_spec::TaskSpec::Similarity;
use log::debug;
use std::clone::Clone;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn expand(
    task: &TaskSpec,
    models: &ModelDescriptors,
    capabilities: &CapabilitySet,
    idle: Option<&IdleNotification>,
) -> Result<Vec<PlannedOperation>, ExpandErrorExpander> {
    let (label, chain) = match task {
        Embedding { task, target_index } => {
            ("embedding", expand_embedding(task, target_index.as_ref(), models, idle)?)
        }
        Similarity(spec) => expand_similarity(spec, models, capabilities)?,
        Other { kind } => {
            return Err(ForeignTaskKind {
                expected: EXPECTED_TASK_KINDSExpander.to_string(),
                got: kind.clone(),
            });
        }
    };
    debug!("expand: task kind {label}, {} operations", chain.len());
    Ok(chain)
}

pub(crate) const EXPECTED_TASK_KINDSExpander: &str = "Embedding/Similarity";
