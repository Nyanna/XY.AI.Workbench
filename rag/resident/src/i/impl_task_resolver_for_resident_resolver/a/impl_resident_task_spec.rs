use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::c::resident_task::ResidentTask;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use crate::a::embedding_input::EmbeddingInput::Many;
use crate::c::resident_task::ResidentTask::Embed;
use crate::c::resident_task::ResidentTask::Search;
use crate::d::scope::Scope::All;
use crate::b::scorer_choice::ScorerChoice::Vector;
use crate::g::task_spec::TaskSpec::Embedding;
use crate::g::task_spec::TaskSpec::Similarity;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use crate::c::resident_task::ResidentTask::File;
use crate::a::embedding_mode::EmbeddingMode::Passage;
impl ResidentTask {
    pub(crate) fn spec(&self) -> TaskSpec {
        match self {
            Embed { texts, mode, model, target, precision } => {
                Embedding {
                    task: EmbeddingTask {
                        input: Many(texts.clone()),
                        model: model.clone(),
                        mode: *mode,
                        precision: *precision,
                        target: None,
                        extensions: Extensions::default(),
                    },
                    target_index: target.as_ref().map(|t| t.index.clone()),
                }
            }
            File { request, model, precision } => {
                let mut extensions = Extensions::default();
                extensions.insert(request.chunking);
                Embedding {
                    task: EmbeddingTask {
                        input: Many(Vec::new()),
                        model: model.clone(),
                        mode: Passage,
                        precision: *precision,
                        target: None,
                        extensions,
                    },
                    target_index: None,
                }
            }
            Search { index, model, top_k, scoring, precision, .. } => {
                Similarity(SimilaritySpec {
                    params: SimilarityParams {
                        index: index.clone(),
                        top_k: *top_k,
                        scope: All,
                        scoring: *scoring,
                        precision: *precision,
                        extensions: Extensions::default(),
                    },
                    model: model.clone(),
                    scorer: Vector(*scoring),
                })
            }
        }
    }
}
