use crate::a::meta_error::MetaError;
use std::string::ToString;

#[test]
fn error_messages_are_stable() {
    assert_eq!(
        MetaError::Truncated { needed: 30, have: 4 }.to_string(),
        "meta truncated: need 30 bytes, have 4"
    );
    assert_eq!(
        MetaError::Trailing { extra: 2 }.to_string(),
        "meta has 2 trailing bytes"
    );
    assert_eq!(
        MetaError::Utf8.to_string(),
        "meta target_file is not valid UTF-8"
    );
}
