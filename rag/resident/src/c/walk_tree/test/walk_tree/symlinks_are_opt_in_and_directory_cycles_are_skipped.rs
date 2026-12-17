use crate::a::resident_error::ResidentError;
use crate::a::source_file::SourceFile;
use crate::c::walk_tree::walk_tree::tests::temp_tree::TempTree;
use crate::a::tree_filter::TreeFilter;
use crate::c::walk_tree::walk_tree::walk_tree;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::os::unix::fs::symlink;
use std::vec::Vec;

#[cfg(unix)]
#[test]
fn symlinks_are_opt_in_and_directory_cycles_are_skipped() {
    let tree = TempTree::new();
    tree.write("a/real.txt", b"text");
    symlink(&tree.0, tree.0.join("a/loop")).unwrap();
    symlink("a/real.txt", tree.0.join("link.txt")).unwrap();
    let mut filter = TreeFilter::default();
    assert_eq!(walk_tree(&tree.0, &filter).unwrap().len(), 1);
    filter.follow_symlinks = true;
    let paths: Vec<_> = walk_tree(&tree.0, &filter).unwrap().into_iter().map(|file| file.rel_path).collect();
    assert_eq!(paths, ["a/real.txt", "link.txt"]);
}
