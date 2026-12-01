use crate::a::unicode_form::UnicodeForm;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

/// Set of normalization steps. Used both as the parameters for the tokenizer
/// normalizer and as the steps an external normalizer declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct NormalizationParams {
    pub(crate) unicode_form: UnicodeForm,
    pub(crate) lowercase: bool,
    pub(crate) strip_accents: bool,
}
