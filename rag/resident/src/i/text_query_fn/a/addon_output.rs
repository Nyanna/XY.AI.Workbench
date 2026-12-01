use crate::f::similarity_report::SimilarityReport;
use std::option::Option;
use std::vec::Vec;

/// What the addons read from a task output.
pub(crate) trait AddonOutput {
    /// Some for an embedding result without target (one vector per input text).
    fn embeddings(&self) -> Option<&[Vec<f32>]>;
    /// Some for a similarity result.
    fn similarity_report(&self) -> Option<&SimilarityReport>;
}
