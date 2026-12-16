use crate::a::resident_error::ResidentError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::index_names::index_names;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::string::ToString;

#[test]
fn stored_and_listed_names_are_merged() {
    let dir = scratch_dirScratchDir("index-names");
    assert_eq!(index_names(&dir, &["docs".to_string()]).unwrap(), vec!["docs".to_string()]);
    create_dir_all(dir.join("nested.parquet")).unwrap();
    write(dir.join("code.parquet"), b"").unwrap();
    write(dir.join("notes.txt"), b"").unwrap();
    let names = index_names(&dir, &["docs".to_string(), "code".to_string()]).unwrap();
    assert_eq!(names, vec!["code".to_string(), "docs".to_string()]);
    let _ = remove_dir_all(&dir);
}
