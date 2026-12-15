use crate::c::walk_tree::tests::temp_tree::TempTree;
use std::fs;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::create_dir;

impl TempTree {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = temp_dir().join(format!("resident-walk-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        create_dir(&root).unwrap();
        Self(root)
    }
}
