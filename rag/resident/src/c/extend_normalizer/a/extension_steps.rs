use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::unicode_form::UnicodeForm::Nfc;
use crate::a::unicode_form::UnicodeForm::Nfd;
use crate::a::unicode_form::UnicodeForm::Nfkc;
use crate::a::unicode_form::UnicodeForm::Nfkd;
use crate::a::unicode_form::UnicodeForm::None;
use std::convert::Into;
use std::vec::Vec;
use tokenizers::NormalizerWrapper;
use tokenizers::normalizers::Lowercase;
use tokenizers::normalizers::NFC;
use tokenizers::normalizers::NFD;
use tokenizers::normalizers::NFKC;
use tokenizers::normalizers::NFKD;
use tokenizers::normalizers::StripAccents;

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
