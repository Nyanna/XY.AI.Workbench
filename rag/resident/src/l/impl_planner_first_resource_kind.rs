use crate::k::planner::Planner;
use crate::a::resource_kind::ResourceKind;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;
use crate::b::scorer_choice::ScorerChoice::Vector;
use crate::g::task_spec::TaskSpec::Embedding;
use crate::g::task_spec::TaskSpec::Other;
use crate::g::task_spec::TaskSpec::Similarity;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Resource kind of the first operation of this task kind. Pure.
    pub(crate) fn first_resource_kind(&self, spec: &TaskSpec) -> Option<ResourceKind> {
        match spec {
            Embedding { .. } => Some(Tokenizer),
            Similarity(similarity) => {
                match similarity.scorer {
                    Vector(_) => Some(Scorer),
                    CrossEncoder(_) => Some(Tokenizer),
                }
            }
            Other { .. } => None,
        }
    }
}
