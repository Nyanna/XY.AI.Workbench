#[cfg(test)]
use crate::b::content_hash_reader::content_hash_reader::tests::flaky::Flaky;
use crate::b::content_hash::content_hash;
use crate::b::content_hash_reader::content_hash_reader::content_hash_reader;
use std::clone::Clone;

#[test]
fn reader_retries_on_interrupted() {
    let data = b"hello interrupted world".to_vec();
    let r = Flaky {
        data: data.clone(),
        pos: 0,
        interrupt_next: true,
    };
    assert_eq!(content_hash_reader(r).unwrap(), content_hash(& data));
}
