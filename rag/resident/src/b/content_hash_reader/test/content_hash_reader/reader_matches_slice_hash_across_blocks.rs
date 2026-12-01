use crate::b::content_hash_reader::a::read_block_size::READ_BLOCK_SIZE;
use crate::b::content_hash::content_hash;
use crate::b::content_hash_reader::content_hash_reader::content_hash_reader;
use std::io::Cursor;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn reader_matches_slice_hash_across_blocks() {
    let data: Vec<u8> = (0..(READ_BLOCK_SIZE * 2 + 123))
        .map(|i| (i % 251) as u8)
        .collect();
    assert_eq!(content_hash_reader(Cursor::new(& data)).unwrap(), content_hash(& data));
    assert_eq!(
        content_hash_reader(Cursor::new(Vec::< u8 >::new())).unwrap(), content_hash(b"")
    );
}
