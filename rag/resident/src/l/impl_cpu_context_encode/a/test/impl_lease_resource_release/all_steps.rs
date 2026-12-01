use crate::b::normalization_params::NormalizationParams;
use crate::a::unicode_form::UnicodeForm;

pub(crate) fn all_steps() -> NormalizationParams {
    NormalizationParams {
        unicode_form: UnicodeForm::Nfkc,
        lowercase: true,
        strip_accents: true,
    }
}
