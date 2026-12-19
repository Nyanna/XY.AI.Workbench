use std::fs::{copy, read, rename, write};
use std::path::Path;
use std::sync::Arc;
use futures::executor::block_on;
use super::{FileIndexRequest, FileIndexTicket};
use crate::a::chunk_meta::ChunkMeta;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use crate::a::entry_id::EntryId;
use crate::a::payload_ref::PayloadRef;
use crate::a::resident_error::ResidentError::IncompatibleFileIndex;
use crate::b::task_options::TaskOptions;
use crate::c::file_index_status::FileIndexStatus::Indexed;
use crate::c::file_task::FileIndexDelta;
use crate::d::index::Index;
use crate::g::index_store::IndexStore;
use crate::p::file_settings::FileIndexConfig;
use crate::q::resident::Resident;
use crate::r::impl_resident_index_file::file_source::FileSource;
use crate::r::impl_resident_index_file::tests::Scratch;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::Relaxed;
use crate::a::tree_filter::TreeFilter;
use crate::b::resident_config::ResidentConfig;
fn resident() -> Resident {
    Resident::open_files(
            FileIndexConfig {
                model_dir: Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("model/multilingual-e5-small"),
                devices: CpuOnly,
                chunking: ChunkingConfig {
                    max_tokens: 18,
                    overlap_tokens: 0,
                },
                max_file_bytes: 64 * 1024,
                workers: Some(2),
            },
            "mirror.v1",
            |_| panic!("a normalized file must not run the query hook"),
        )
        .unwrap()
}
fn submit(
    resident: &Resident,
    root: &Path,
    name: &str,
    index_path: &Path,
    delta: Option<FileIndexDelta>,
) -> FileIndexTicket {
    resident
        .submit_file_index(
            FileIndexRequest {
                document_root: root,
                relative_path: Path::new(name),
                index_path,
                delta,
                persist: true,
            },
            TaskOptions::default(),
        )
        .unwrap()
}
#[test]
fn file_tasks_finish_after_all_branches_are_saved() {
    let scratch = Scratch::new();
    let resident = resident();
    let long_line = "Chamäleon observes the animals from a branch in the forest.\n";
    let large_text = long_line.repeat(180);
    write(scratch.0.join("long.txt"), &large_text).unwrap();
    write(scratch.0.join("short.txt"), "an unrelated passage").unwrap();
    let large_path = scratch.0.join("long.parquet");
    let small_path = scratch.0.join("short.parquet");
    let large = submit(&resident, &scratch.0, "long.txt", &large_path, None);
    let small = submit(&resident, &scratch.0, "short.txt", &small_path, None);
    assert_eq!(
        block_on(Resident::complete_file_index(small)).unwrap(), Indexed { embedded : 1 }
    );
    let Indexed { embedded } = block_on(Resident::complete_file_index(large)).unwrap()
    else { panic!("missing file index") };
    assert!(embedded > 100);
    let index = resident.open_file_index(&large_path).unwrap();
    let entries = index.stamps();
    assert_eq!(entries.len(), embedded);
    let mut covered = [false; 180];
    for (id, _) in entries {
        let meta = ChunkMeta::decode(&index.read(id).meta).unwrap();
        let start = meta.line_start as usize - 1;
        let end = meta.line_end as usize - 1;
        assert_eq!(meta.byte_start as usize, start * long_line.len());
        assert_eq!(meta.byte_end as usize, end * long_line.len());
        covered[start..end].fill(true);
    }
    assert!(covered.into_iter().all(| seen | seen));
    rename(large_path, scratch.0.join("published.parquet")).unwrap();
    resident.shutdown().unwrap();
    assert!(! scratch.0.join("long.parquet").exists());
}
#[test]
fn delta_keeps_compatible_rows_and_rejects_an_incompatible_copy() {
    let scratch = Scratch::new();
    let resident = resident();
    let text_path = scratch.0.join("mirror.txt");
    let published = scratch.0.join("old.parquet");
    let staging = scratch.0.join("stage.parquet");
    let files = resident.file_settings().unwrap();
    write(&text_path, "unchanged\nold\nlast\n").unwrap();
    let source = FileSource::read(&scratch.0, Path::new("mirror.txt"), 1024)
        .unwrap()
        .unwrap();
    let offsets = source.line_offsets();
    let store = Arc::new(
        IndexStore::open_target(&published, &files.header, false).unwrap(),
    );
    for line in 1..=3 {
        let meta = source
            .chunk_meta(line..line + 1, line - 1, &offsets)
            .unwrap()
            .encode();
        let vector = vec![line as u8; files.header.vector_bytes()];
        store
            .write(
                EntryId(line as u64),
                PayloadRef {
                    vector: &vector,
                    meta: &meta,
                },
            )
            .unwrap();
    }
    store.save().unwrap();
    let before = read(&published).unwrap();
    copy(&published, &staging).unwrap();
    write(&text_path, "unchanged\nchanged\nlast\n").unwrap();
    let delta = FileIndexDelta {
        remove: vec![2..3],
        add: vec![2..3],
    };
    let task = submit(
        &resident,
        &scratch.0,
        "mirror.txt",
        &staging,
        Some(delta.clone()),
    );
    assert_eq!(
        block_on(Resident::complete_file_index(task)).unwrap(), Indexed { embedded : 1 }
    );
    let staged = resident.open_file_index(&staging).unwrap();
    assert!(staged.stamp(EntryId(2)).is_none());
    assert_eq!(staged.read(EntryId(1)).vector, store.read(EntryId(1)).vector);
    assert_eq!(staged.read(EntryId(3)).vector, store.read(EntryId(3)).vector);
    let last = ChunkMeta::decode(&staged.read(EntryId(3)).meta).unwrap();
    assert_eq!(last.byte_start, "unchanged\nchanged\n".len() as u64);
    assert_eq!(read(& published).unwrap(), before);
    let incompatible_path = scratch.0.join("incompatible.parquet");
    let mut different = files.header.clone();
    different.preprocessing_id.push_str(".old");
    let incompatible = IndexStore::open_target(&incompatible_path, &different, false)
        .unwrap();
    let payload = store.read(EntryId(1));
    incompatible
        .write(
            EntryId(1),
            PayloadRef {
                vector: &payload.vector,
                meta: &payload.meta,
            },
        )
        .unwrap();
    incompatible.save().unwrap();
    let before = read(&incompatible_path).unwrap();
    let task = submit(
        &resident,
        &scratch.0,
        "mirror.txt",
        &incompatible_path,
        Some(delta),
    );
    assert!(
        matches!(block_on(Resident::complete_file_index(task)),
        Err(IncompatibleFileIndex))
    );
    assert_eq!(read(& incompatible_path).unwrap(), before);
    resident.shutdown().unwrap();
}
#[test]
fn a_non_persisting_file_task_can_be_saved_by_its_caller() {
    let scratch = Scratch::new();
    let path = scratch.0.join("manual.parquet");
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    let resident = Resident::open_files(
            FileIndexConfig {
                model_dir: Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("model/multilingual-e5-small"),
                devices: CpuOnly,
                chunking: ChunkingConfig {
                    max_tokens: 32,
                    overlap_tokens: 0,
                },
                max_file_bytes: 4096,
                workers: Some(2),
            },
            "query.v1",
            move |query| {
                seen.fetch_add(1, Relaxed);
                query.to_lowercase()
            },
        )
        .unwrap();
    write(scratch.0.join("mirror.txt"), "Tropical fruits\nMangoes and papayas\n")
        .unwrap();
    let ticket = resident
        .submit_file_index(
            FileIndexRequest {
                document_root: &scratch.0,
                relative_path: Path::new("mirror.txt"),
                index_path: &path,
                delta: None,
                persist: false,
            },
            TaskOptions::default(),
        )
        .unwrap();
    let (status, index) = block_on(Resident::complete_file_index_with_handle(ticket))
        .unwrap();
    assert_eq!(status, Indexed { embedded : 1 });
    assert!(! path.exists());
    assert_eq!(calls.load(Relaxed), 0);
    index.unwrap().save().unwrap();
    let index = resident.open_file_index(&path).unwrap();
    let hits = resident
        .search_file_index(&index, "MANGO", 1, TaskOptions::default())
        .unwrap();
    assert_eq!(hits[0].line_range, 1..3);
    assert_eq!(calls.load(Relaxed), 1);
    resident.shutdown().unwrap();
}
#[test]
fn shutdown_flushes_a_dirty_managed_index() {
    let scratch = Scratch::new();
    let config = ResidentConfig {
        model_dir: Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("model/multilingual-e5-small"),
        index_dir: scratch.0.clone(),
        devices: CpuOnly,
        chunking: ChunkingConfig {
            max_tokens: 18,
            overlap_tokens: 0,
        },
        filter: TreeFilter::default(),
        workers: Some(2),
        indexes: vec!["managed".to_owned()],
    };
    let resident = Resident::open(config).unwrap();
    let index = resident.index_handle("managed").unwrap();
    let header = index.header.as_ref().unwrap().clone();
    let path = scratch.0.join("managed.parquet");
    let meta = ChunkMeta {
        root: scratch.0.display().to_string(),
        path: "source.txt".into(),
        byte_start: 0,
        byte_end: 6,
        line_start: 1,
        line_end: 2,
        chunk: 0,
        file_len: 6,
        mtime_secs: 0,
        mtime_nanos: Some(0),
    }
        .encode();
    index
        .write(
            EntryId(1),
            PayloadRef {
                vector: &vec![0; header.vector_bytes()],
                meta: &meta,
            },
        )
        .unwrap();
    assert!(! path.exists());
    resident.shutdown().unwrap();
    let store = IndexStore::open_path(&path, &header).unwrap();
    assert_eq!(store.stamps().len(), 1);
}
