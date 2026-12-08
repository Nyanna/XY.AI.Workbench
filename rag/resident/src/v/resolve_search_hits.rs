use crate::b::hit_result::HitResult;
use crate::d::index::Index;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::resident_error::ResidentError;
use crate::t::search_hit::SearchHit;
use crate::v::file_mtime::file_mtime;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::str;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) fn resolve_search_hits(
    index: &dyn Index,
    hits: Vec<HitResult>,
    discarded: &AtomicU64,
) -> Result<Vec<SearchHit>, ResidentError> {
    let mut resolved = Vec::with_capacity(hits.len());
    for hit in hits {
        let entry = index.read(hit.id);
        if entry.vector.is_empty() && entry.meta.is_empty() {
            discarded.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let meta = ChunkMeta::decode(&entry.meta).map_err(|error| {
            ResidentError::Index(format!("entry {:?}: invalid chunk metadata: {error}", hit.id))
        })?;
        let path = Path::new(&meta.root).join(&meta.path);
        let snippet = read_snippet(&path, &meta);
        resolved.push(SearchHit {
            path,
            byte_range: meta.byte_start..meta.byte_end,
            line_range: meta.line_start..meta.line_end,
            chunk: meta.chunk,
            score: hit.score,
            stale: hit.stale || snippet.is_none(),
            snippet: snippet.unwrap_or_default(),
        });
    }
    Ok(resolved)
}

fn read_snippet(path: &Path, chunk: &ChunkMeta) -> Option<String> {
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
    file.seek(SeekFrom::Start(chunk.byte_start)).ok()?;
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

#[cfg(test)]
#[path = "test/resolve_search_hits.rs"]
mod tests;
