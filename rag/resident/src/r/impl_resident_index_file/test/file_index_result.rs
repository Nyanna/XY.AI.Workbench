use super::SnapshotArtifact;
use crate::a::d_type_d::DTypeD::F16;
use crate::a::entry_id::EntryId;
use crate::a::shared_bytes::SharedBytes;
use crate::a::snapshot_token::SnapshotToken;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::b::entry_data::EntryData;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::d::index::Index;
use crate::d::snapshot::Snapshot;
use crate::g::open_entry_store::open_entry_store;
use crate::r::impl_resident_index_file::tests::Scratch;
use half::f16;
#[test]
fn snapshot_round_trips_at_the_exact_path_without_a_model() {
    let dir = Scratch::new();
    let mut descriptor = ModelDescriptor::e5_small_default(&dir.0, F16);
    descriptor.dimension = 2;
    let header = IndexHeader::from_descriptor(
            &descriptor,
            "fixture",
            TokenizerFingerprint("fnv1a64:000000000000002a".to_owned()),
            "resident.file.v1:fixture",
        )
        .unwrap();
    let id = EntryId(1);
    let stamp = Stamp(1);
    let source = SourceRef {
        target_file: "source.txt".to_owned(),
        char_start: 4,
        char_end: 7,
        extension: vec![1, 2, 3],
    };
    let vector = SharedBytes(
        [1.5, -2.0]
            .into_iter()
            .flat_map(|x| f16::from_f32(x).to_le_bytes())
            .collect::<Vec<_>>()
            .into(),
    );
    let entry = SnapshotEntry {
        id,
        stamp,
        data: EntryData::new(vector.clone(), source.clone()),
    };
    let result = SnapshotArtifact {
        header: header.clone(),
        snapshot: Snapshot {
            token: SnapshotToken(0),
            max_stamp: 1,
            entries: vec![entry],
        },
    };
    let path = dir.0.join(".index.parquet");
    assert!(! path.exists());
    assert!(open_entry_store(& path, & header, true).is_err());
    assert!(result.write_parquet(& dir.0.join("missing/target.parquet")).is_err());
    result.write_parquet(&path).unwrap();
    assert!(! dir.0.join(".index.parquet.tmp").exists());
    let index = open_entry_store(&path, &header, true).unwrap();
    assert_eq!(index.dtype(), F16);
    assert_eq!(index.stamps(), [(id, stamp)]);
    let payload = index.read(id);
    assert_eq!(payload.vector, vector);
    assert_eq!(SourceRef::from_meta(& payload.meta.0).unwrap(), source);
    let mut incompatible = header;
    incompatible.preprocessing_id = "resident.chunk_meta.v1".to_owned();
    assert!(open_entry_store(& path, & incompatible, true).is_err());
}
