use crate::a::resident_error::ResidentError;
use crate::a::source_file::SourceFile;
use crate::c::walk_tree::walk_tree::tests::temp_tree::TempTree;
use crate::a::tree_filter::TreeFilter;
use crate::c::walk_tree::walk_tree::walk_tree;
use std::cmp::PartialEq;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn root_errors_keep_the_requested_path() {
    let tree = TempTree::new();
    tree.write("file.txt", b"text");
    for path in [tree.0.join("absent"), tree.0.join("file.txt")] {
        assert!(matches!(walk_tree(&path, &TreeFilter::default()), Err(ResidentError::Io { path: failed, .. }) if failed == path));
    }
}
