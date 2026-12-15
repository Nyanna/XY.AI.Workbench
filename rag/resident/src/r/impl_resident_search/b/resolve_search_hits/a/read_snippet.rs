use crate::a::chunk_meta::ChunkMeta;
use crate::a::file_mtime::file_mtime;
use std::borrow::ToOwned;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::fs::File;
use std::io::Read;
use std::io::Seek;
use std::io::SeekFrom;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::str;
use std::string::String;
use std::io::SeekFrom::Start;

pub(crate) fn read_snippet(path: &Path, chunk: &ChunkMeta) -> Option<String> {
    const MAX_CHARS: usize = 400;
    const MAX_BYTES: usize = MAX_CHARS * 4;

    let mut file = File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    let (secs, nanos) = file_mtime(&metadata)?;
    if !metadata.is_file()
        || metadata.len() != chunk.file_len
        || secs != chunk.mtime_secs
        || chunk.mtime_nanos.is_some_and(|expected| nanos != expected)
        || chunk.byte_end > metadata.len()
    {
        return None;
    }
    let len = chunk.byte_end.checked_sub(chunk.byte_start)?;
    let mut buffer = [0; MAX_BYTES];
    let bytes = &mut buffer[..len.min(MAX_BYTES as u64) as usize];
    file.seek(Start(chunk.byte_start)).ok()?;
    file.read_exact(bytes).ok()?;
    let after = file.metadata().ok()?;
    if after.len() != metadata.len() || file_mtime(&after)? != (secs, nanos) {
        return None;
    }
    let text = match str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) if error.error_len().is_none() && len > MAX_BYTES as u64 => {
            str::from_utf8(&bytes[..error.valid_up_to()]).ok()?
        }
        Err(_) => return None,
    };
    let end = text.char_indices().nth(MAX_CHARS).map_or(text.len(), |(offset, _)| offset);
    Some(text[..end].to_owned())
}
