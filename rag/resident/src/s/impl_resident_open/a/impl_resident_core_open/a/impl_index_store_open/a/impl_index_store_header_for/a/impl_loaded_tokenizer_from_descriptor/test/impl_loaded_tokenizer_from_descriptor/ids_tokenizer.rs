use crate::c::loaded_tokenizer::LoadedTokenizer;
use std::vec::Vec;

pub(crate) fn idsTokenizer(t: &LoadedTokenizer, text: &str) -> Vec<u32> {
    t.tokenizer().encode(text, true).unwrap().get_ids().to_vec()
}
