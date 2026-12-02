use crate::a::entry_id::EntryId;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::entry_id_for::entry_id_for;
use crate::t::resident_fixtures::sample_meta::sample_meta;

/// Location of chunk `chunk` of the sample file and its entry id in index `docs`.
pub(crate) fn chunk_meta_for(chunk: u32) -> (EntryId, ChunkMeta) {
    let meta = ChunkMeta { chunk, ..sample_meta() };
    (entry_id_for("docs", &meta.path, meta.chunk), meta)
}
