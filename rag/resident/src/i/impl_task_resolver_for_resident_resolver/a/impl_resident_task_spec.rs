use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::c::resident_task::ResidentTask;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;

impl ResidentTask {
    pub(crate) fn spec(&self) -> TaskSpec {
        match self {
            ResidentTask::Embed { texts, mode, model, target } => {
                TaskSpec::Embedding {
                    task: EmbeddingTask {
                        input: EmbeddingInput::Many(texts.clone()),
                        model: model.clone(),
                        mode: *mode,
                        target: None,
                        extensions: Extensions::default(),
                    },
                    target_index: target.as_ref().map(|t| t.index.clone()),
                }
            }
            ResidentTask::Search { index, model, top_k, scoring, precision, .. } => {
                TaskSpec::Similarity(SimilaritySpec {
                    params: SimilarityParams {
                        index: index.clone(),
                        top_k: *top_k,
                        scope: Scope::All,
                        scoring: *scoring,
                        precision: *precision,
                        extensions: Extensions::default(),
                    },
                    model: model.clone(),
                    scorer: ScorerChoice::Vector(*scoring),
                })
            }
        }
    }
}
