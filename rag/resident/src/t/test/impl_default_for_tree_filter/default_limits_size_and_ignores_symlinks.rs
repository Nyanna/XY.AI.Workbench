use crate::t::tree_filter::TreeFilter;

#[test]
fn default_limits_size_and_ignores_symlinks() {
    let filter = TreeFilter::default();
    assert!(filter.max_file_bytes > 0);
    assert!(!filter.follow_symlinks);
}
