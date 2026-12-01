use crate::a::mismatch::Mismatch;
use std::borrow::ToOwned;

impl Mismatch {
    pub(crate) fn new(key: &str, expected: &str, found: &str) -> Mismatch {
        Mismatch {
            key: key.to_owned(),
            expected: expected.to_owned(),
            found: found.to_owned(),
        }
    }
}
