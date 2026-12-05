use crate::t::index_names::index_names;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use std::fs;

#[test]
fn stored_and_listed_names_are_merged() {
    let dir = scratch_dir("index-names");
    assert_eq!(index_names(&dir, &["docs".to_string()]).unwrap(), vec!["docs".to_string()]);
    fs::create_dir_all(dir.join("nested.parquet")).unwrap();
    fs::write(dir.join("code.parquet"), b"").unwrap();
    fs::write(dir.join("notes.txt"), b"").unwrap();
    let names = index_names(&dir, &["docs".to_string(), "code".to_string()]).unwrap();
    assert_eq!(names, vec!["code".to_string(), "docs".to_string()]);
    let _ = fs::remove_dir_all(&dir);
}
