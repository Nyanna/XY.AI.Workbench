use crate::k::planner::Planner;
use crate::a::resource_kind::ResourceKind;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Resource kind of the first operation of this task kind. Pure.
    pub(crate) fn first_resource_kind(&self, spec: &TaskSpec) -> Option<ResourceKind> {
        match spec {
            TaskSpec::Embedding { .. } => Some(ResourceKind::Tokenizer),
            TaskSpec::Similarity(similarity) => {
                match similarity.scorer {
                    ScorerChoice::Vector(_) => Some(ResourceKind::Scorer),
                    ScorerChoice::CrossEncoder(_) => Some(ResourceKind::Tokenizer),
                }
            }
            TaskSpec::Other { .. } => None,
        }
    }
}
