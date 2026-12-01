use crate::t::tree_filter::TreeFilter;

#[test]
fn default_skips_build_and_vcs_dirs() {
    let filter = TreeFilter::default();
    for dir in [".git", "target", ".bin", "node_modules"] {
        assert!(filter.skip_dirs.iter().any(|d| d == dir), "missing {dir}");
    }
}
