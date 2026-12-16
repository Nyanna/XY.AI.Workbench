use crate::a::chunk_meta::ChunkMeta;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::file_chunk::file_chunk;
use crate::a::file_mtime::file_mtime;
use crate::r::impl_resident_search::b::resolve_search_hits::a::read_snippet::read_snippet;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::fs::File;
use std::fs::create_dir;
use std::fs::metadata;
use std::fs::remove_dir_all;
use std::fs::write;
use std::ops::Add;
use std::time::Duration;
use std::time::UNIX_EPOCH;

#[test]
fn caps_snippets_at_a_utf8_boundary_and_rejects_same_second_edits() {
    let root = scratch_dirScratchDir("search-snippet");
    create_dir(&root).unwrap();
    let path = root.join("a.txt");
    let text = format!("a{}", "🦀".repeat(500));
    let epoch = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    write(&path, &text).unwrap();
    File::open(&path).unwrap().set_modified(epoch + Duration::from_millis(100)).unwrap();
    let meta = file_chunk(&root, "a.txt", 0, text.len() as u64);
    let snippet = read_snippet(&path, &meta).unwrap();
    assert_eq!(snippet, format!("a{}", "🦀".repeat(399)));

    write(&path, text.replace('a', "b")).unwrap();
    File::open(&path).unwrap().set_modified(epoch + Duration::from_millis(200)).unwrap();
    let changed = metadata(&path).unwrap();
    assert_eq!(changed.len(), meta.file_len);
    assert_eq!(file_mtime(&changed).unwrap().0, meta.mtime_secs);
    assert!(read_snippet(&path, &meta).is_none());
    remove_dir_all(root).unwrap();
}
