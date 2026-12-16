use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::c::extend_normalizer::a::extension_steps::extension_steps;
use crate::a::tokenizer_load_error::TokenizerLoadError::Normalization;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use tokenizers::Tokenizer;
use tokenizers::normalizers::Sequence;

pub(crate) fn extend_normalizer(
    tokenizer: &mut Tokenizer,
    id: &str,
    n: ResolvedNormalization,
) -> Result<(), TokenizerLoadError> {
    if n == ResolvedNormalization::default() {
        return Ok(());
    }
    let mut steps = extension_steps(n);
    if let Some(existing) = tokenizer.get_normalizer() {
        steps.push(existing.clone());
    }
    tokenizer
        .with_normalizer(Some(Sequence::new(steps)))
        .map(|_| ())
        .map_err(|e| Normalization {
            id: id.to_string(),
            cause: e.to_string(),
        })
}
