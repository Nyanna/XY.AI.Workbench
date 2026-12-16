use crate::a::chunk_meta::ChunkMeta;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::index::Index;
use crate::a::meta_error::MetaError;
use crate::b::payload_index::PayloadIndex;
use crate::a::resident_error::ResidentError;
use crate::r::impl_resident_search::a::search_hit::SearchHit;
use crate::a::shared_bytes::SharedBytes;
use crate::r::impl_resident_search::b::resolve_search_hits::a::read_snippet::read_snippet;
use crate::a::resident_error::ResidentError::Index as ResidentErrorIndex;
use std::path::Path;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::vec::Vec;

pub(crate) fn resolve_search_hits(
    index: &dyn Index,
    hits: Vec<HitResult>,
    discarded: &AtomicU64,
) -> Result<Vec<SearchHit>, ResidentError> {
    let mut resolved = Vec::with_capacity(hits.len());
    for hit in hits {
        let entry = index.read(hit.id);
        if entry.vector.is_empty() && entry.meta.is_empty() {
            discarded.fetch_add(1, Relaxed);
            continue;
        }
        let meta = ChunkMeta::decode(&entry.meta).map_err(|error| {
            ResidentErrorIndex(format!("entry {:?}: invalid chunk metadata: {error}", hit.id))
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
