use crate::a::embedding_mode::EmbeddingMode;
use crate::a::index_id::IndexId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::a::scoring::Scoring;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::string::String;
use std::vec::Vec;
use crate::c::file_task::FileTask;
/// Task data of the resident engine.
///
/// Operation I/O contract. `rows` comes from the input (texts, token sequences, write-plan
/// entries); `dim` comes from `OperationParams::dimension` and, for steps without one, from the
/// `ModelDescriptor::dimension` of the step's model. Floats are row-major.
///
/// | Operation       | Input                                  | Output                                        |
/// |-----------------|----------------------------------------|-----------------------------------------------|
/// | Tokenization    | `Ram(TextList)`                        | `Ram(TokenSequences)`, `OperationConfig::prefix` prepended, at most `max_seq_len` tokens |
/// | Embedding       | `Ram(TokenSequences)`                  | `Device(..)` if `!materialize`, else `Ram(Floats)` rows×dim, already pooled and normalized as the model descriptor requires |
/// | Pooling         | Embedding output                       | rows×dim; identity on pooled rows             |
/// | L2Normalization | Pooling output                         | rows×dim, unit length; idempotent             |
/// | DeviceToRam     | `Device(..)`                           | `Ram(Floats)`                                 |
/// | IndexWrite      | `Ram(Floats)` or `Device(..)` rows×dim, rows = entries | `Ram(HitList)` with `(EntryId, 0.0)` per row |
/// | Similarity      | `Ram(Floats)` dim (one query)          | `Ram(HitList)` (CPU) or `Ram(ScoredHitResult)` (GPU, with stale flags), every candidate, rank order |
/// | TopK            | `Ram(HitList)` or `Ram(ScoredHitResult)` | the input's form, rank order, at most `top_k` |
///
/// The encoders fuse pooling and normalization, which is why their output is already rows×dim.
/// Rank order: score descending, ties by entry id ascending, NaN last. Steps with
/// `materialize == true` never emit `Device(..)`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ResidentTask {
    Embed {
        texts: Vec<String>,
        mode: EmbeddingMode,
        model: ModelId,
        target: Option<IndexWriteRequest>,
        precision: Precision,
    },
    File { request: FileTask, model: ModelId, precision: Precision },
    Search {
        query: Vec<f32>,
        index: IndexId,
        model: ModelId,
        top_k: usize,
        scoring: Scoring,
        /// Task-wide wish; each executing subengine selects from its own calibrated profiles.
        precision: Precision,
    },
}
