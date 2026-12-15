use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use crate::d::text_preprocessor::TextPreprocessor;
use std::borrow::Cow;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result;
use std::sync::Arc;

#[test]
fn apply_does_not_catch_panics() {
    struct Panicking;
    impl TextNormalizer for Panicking {
        fn normalize<'a>(&self, _text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
            panic!("boom");
        }
    }
    let pre = TextPreprocessor::new(Some(Arc::new(Panicking)));
    let result = catch_unwind(
        AssertUnwindSafe(|| {
            let _ = pre.apply("x");
        }),
    );
    assert!(result.is_err());
}
