use crate::a::chunk_meta::ChunkMeta;
use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::sample_meta::sample_meta;

/// Location of chunk `chunk` of the sample file and its entry id in index `docs`.
pub(crate) fn chunk_meta_for(chunk: u32) -> (EntryId, ChunkMeta) {
    let meta = ChunkMeta { chunk, ..sample_meta() };
    (entry_id_for("docs", &meta.path, meta.chunk), meta)
}
