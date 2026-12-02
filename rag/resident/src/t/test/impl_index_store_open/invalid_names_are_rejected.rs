use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;

#[test]
fn invalid_names_are_rejected() {
    let dir = scratch_dir("store-invalid-name");
    for name in ["", ".", "..", "a/b", "a\\b"] {
        assert!(
            matches!(IndexStore::open(&dir, name, &e5_descriptor()), Err(ResidentError::Config(_))),
            "{name:?}"
        );
    }
    assert!(!dir.exists());
}
