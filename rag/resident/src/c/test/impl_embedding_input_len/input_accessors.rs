use crate::a::embedding_input::EmbeddingInput;
use std::convert::Into;
use std::string::ToString;

#[test]
fn input_accessors() {
    let i: EmbeddingInput = "q".into();
    assert_eq!(i.texts(), & ["q".to_string()]);
    assert_eq!(i.len(), 1);
    assert!(! i.is_empty());
    assert!(EmbeddingInput::Many(vec![]).is_empty());
}
