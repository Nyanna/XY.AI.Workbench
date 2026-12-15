use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::unicode_form::UnicodeForm;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use tokenizers::NormalizerWrapper;
use tokenizers::Tokenizer;
use tokenizers::normalizers::Lowercase;
use tokenizers::normalizers::NFC;
use tokenizers::normalizers::NFD;
use tokenizers::normalizers::NFKC;
use tokenizers::normalizers::NFKD;
use tokenizers::normalizers::Sequence;
use tokenizers::normalizers::StripAccents;
use crate::a::tokenizer_load_error::TokenizerLoadError::Normalization;
use crate::a::unicode_form::UnicodeForm::Nfc;
use crate::a::unicode_form::UnicodeForm::Nfd;
use crate::a::unicode_form::UnicodeForm::Nfkc;
use crate::a::unicode_form::UnicodeForm::Nfkd;
use crate::a::unicode_form::UnicodeForm::None;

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

pub(crate) fn extension_steps(n: ResolvedNormalization) -> Vec<NormalizerWrapper> {
    let mut steps: Vec<NormalizerWrapper> = Vec::new();
    if n.strip_accents {
        match n.unicode_form {
            Nfkc | Nfkd => steps.push(NFKD.into()),
            _ => steps.push(NFD.into()),
        }
        steps.push(StripAccents.into());
    }
    if n.lowercase {
        steps.push(Lowercase.into());
    }
    match n.unicode_form {
        None => {}
        Nfc => steps.push(NFC.into()),
        Nfd => steps.push(NFD.into()),
        Nfkc => steps.push(NFKC.into()),
        Nfkd => steps.push(NFKD.into()),
    }
    steps
}
