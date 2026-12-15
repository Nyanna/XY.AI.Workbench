use crate::a::normalize_error::NormalizeError;
use crate::d::text_preprocessor::TextPreprocessor;
use std::option::Option::None;

#[test]
fn apply_never_performs_tokenizer_steps() {
    let pre = TextPreprocessor::new(None);
    let text = "Éa\u{301}ＡＢ";
    assert_eq!(pre.apply(text).unwrap(), text);
}
