use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::index_store::IndexStore;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::sample_vector::sample_vector;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::v::file_mtime::file_mtime;
use crate::v::resolve_search_hits::{read_snippet, resolve_search_hits};
use std::fs::{self, File};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

fn file_chunk(root: &Path, path: &str, start: u64, end: u64) -> ChunkMeta {
    let stat = fs::metadata(root.join(path)).unwrap();
    let (mtime_secs, mtime_nanos) = file_mtime(&stat).unwrap();
    ChunkMeta {
        path: path.into(),
        root: root.to_str().unwrap().into(),
        byte_start: start,
        byte_end: end,
        line_start: 2,
        line_end: 3,
        chunk: 1,
        file_len: stat.len(),
        mtime_secs,
        mtime_nanos: Some(mtime_nanos),
    }
}

#[test]
fn resolves_the_location_and_counts_entries_deleted_since_scoring() {
    let root = scratch_dir("resolve-hits");
    fs::create_dir_all(root.join("nested")).unwrap();
    let rel_path = "nested/a.txt";
    let path = root.join(rel_path);
    fs::write(&path, "first\ngrün\nthird\n").unwrap();
    let meta = file_chunk(&root, rel_path, 6, 6 + "grün\n".len() as u64);
    let descriptor = e5_descriptor();
    let store = IndexStore::open(&root, "docs", &descriptor).unwrap();
    let index = store.index();
    let vector = sample_vector(descriptor.storage_dtype, descriptor.dimension);
    let live = EntryId(1);
    let deleted = EntryId(2);
    store.upsert(live, &vector, &meta).unwrap();
    store.upsert(deleted, &vector, &meta).unwrap();
    let ranked = vec![
        HitResult { id: deleted, score: 0.9, stale: false },
        HitResult { id: live, score: 0.5, stale: true },
    ];
    assert!(index.delete(deleted).unwrap().is_some());

    let discarded = AtomicU64::new(0);
    let hits = resolve_search_hits(index.as_ref(), ranked, &discarded).unwrap();
    assert_eq!(discarded.load(Ordering::Relaxed), 1);
    assert_eq!(hits.len(), 1);
    let hit = &hits[0];
    assert_eq!(hit.path, path);
    assert_eq!(hit.byte_range, meta.byte_start..meta.byte_end);
    assert_eq!(hit.line_range, 2..3);
    assert_eq!(hit.chunk, 1);
    assert_eq!(hit.score, 0.5);
    assert!(hit.stale);
    assert_eq!(hit.snippet, "grün\n");
    drop(index);
    drop(store);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn caps_snippets_at_a_utf8_boundary_and_rejects_same_second_edits() {
    let root = scratch_dir("search-snippet");
    fs::create_dir(&root).unwrap();
    let path = root.join("a.txt");
    let text = format!("a{}", "🦀".repeat(500));
    let epoch = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    fs::write(&path, &text).unwrap();
    File::open(&path).unwrap().set_modified(epoch + Duration::from_millis(100)).unwrap();
    let meta = file_chunk(&root, "a.txt", 0, text.len() as u64);
    let snippet = read_snippet(&path, &meta).unwrap();
    assert_eq!(snippet, format!("a{}", "🦀".repeat(399)));

    fs::write(&path, text.replace('a', "b")).unwrap();
    File::open(&path).unwrap().set_modified(epoch + Duration::from_millis(200)).unwrap();
    let changed = fs::metadata(&path).unwrap();
    assert_eq!(changed.len(), meta.file_len);
    assert_eq!(file_mtime(&changed).unwrap().0, meta.mtime_secs);
    assert!(read_snippet(&path, &meta).is_none());
    fs::remove_dir_all(root).unwrap();
}
