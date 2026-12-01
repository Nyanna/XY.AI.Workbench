use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::unicode_form::UnicodeForm;
use std::cmp::PartialEq;

pub(crate) fn same(resolved: ResolvedNormalization, params: NormalizationParams) -> bool {
    resolved.unicode_form == params.unicode_form
        && resolved.lowercase == params.lowercase
        && resolved.strip_accents == params.strip_accents
}
