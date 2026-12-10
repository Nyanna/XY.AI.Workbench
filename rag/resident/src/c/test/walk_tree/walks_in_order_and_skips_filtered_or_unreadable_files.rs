use crate::a::resident_error::ResidentError;
use crate::a::source_file::SourceFile;
#[cfg(test)]
use crate::c::walk_tree::tests::temp_tree::TempTree;
use crate::a::tree_filter::TreeFilter;
use crate::b::visit_tree::visit_tree::visit_tree;
use std::convert::Into;
use std::default::Default;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn walks_in_order_and_skips_filtered_or_unreadable_files() {
    let tree = TempTree::new();
    tree.write("z.TXT", b"last");
    tree.write("a/sub/b.txt", "grün".as_bytes());
    tree.write("a/a.txt", b"first");
    tree.write(".git/ignored.txt", b"hidden");
    tree.write("a/.hidden/ignored.txt", b"hidden");
    tree.write("excluded/ignored.txt", b"excluded");
    tree.write("binary.txt", b"a\0b");
    tree.write("bad.txt", &[0xff]);
    tree.write("large.txt", &[b'a'; 17]);
    tree.write("other.png", b"wrong suffix");
    let filter = TreeFilter {
        extensions: vec!["txt".into()],
        skip_dirs: vec!["excluded".into()],
        max_file_bytes: 16,
        ..TreeFilter::default()
    };
    let mut seen = Vec::new();
    let skipped = visit_tree(&tree.0, &filter, |file, text| {
        assert_eq!(file.abs_path, tree.0.join(&file.rel_path));
        assert_eq!(file.len, text.len() as u64);
        assert!(file.mtime_secs > 0);
        seen.push(file.rel_path);
        Ok(())
    }).unwrap();
    assert_eq!(seen, ["a/a.txt", "a/sub/b.txt", "z.TXT"]);
    assert_eq!(skipped, 4);
}
