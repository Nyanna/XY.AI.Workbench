use crate::b::normalization_params::NormalizationParams;
use crate::a::unicode_form::UnicodeForm;
use crate::a::unicode_form::UnicodeForm::Nfkc;

pub(crate) fn all_steps() -> NormalizationParams {
    NormalizationParams {
        unicode_form: Nfkc,
        lowercase: true,
        strip_accents: true,
    }
}
