use super::{visit_tree, walk_tree};
use crate::t::resident_error::ResidentError;
use crate::t::tree_filter::TreeFilter;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

struct TempTree(PathBuf);

impl TempTree {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("resident-walk-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, bytes: &[u8]) {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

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

#[cfg(unix)]
#[test]
fn symlinks_are_opt_in_and_directory_cycles_are_skipped() {
    let tree = TempTree::new();
    tree.write("a/real.txt", b"text");
    std::os::unix::fs::symlink(&tree.0, tree.0.join("a/loop")).unwrap();
    std::os::unix::fs::symlink("a/real.txt", tree.0.join("link.txt")).unwrap();
    let mut filter = TreeFilter::default();
    assert_eq!(walk_tree(&tree.0, &filter).unwrap().len(), 1);
    filter.follow_symlinks = true;
    let paths: Vec<_> = walk_tree(&tree.0, &filter).unwrap().into_iter().map(|file| file.rel_path).collect();
    assert_eq!(paths, ["a/real.txt", "link.txt"]);
}

#[test]
fn root_errors_keep_the_requested_path() {
    let tree = TempTree::new();
    tree.write("file.txt", b"text");
    for path in [tree.0.join("absent"), tree.0.join("file.txt")] {
        assert!(matches!(walk_tree(&path, &TreeFilter::default()), Err(ResidentError::Io { path: failed, .. }) if failed == path));
    }
}
