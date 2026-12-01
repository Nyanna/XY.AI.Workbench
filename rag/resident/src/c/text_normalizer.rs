use crate::b::normalization_params::NormalizationParams;
use crate::a::normalize_error::NormalizeError;
use std::borrow::Cow;
use std::default::Default;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// External text normalizer. Swappable and usable concurrently.
pub(crate) trait TextNormalizer: Send + Sync {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError>;
    /// Steps this normalizer performs itself (default: none).
    fn performed_steps(&self) -> NormalizationParams {
        NormalizationParams::default()
    }
}
