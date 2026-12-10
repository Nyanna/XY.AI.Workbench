#[cfg(test)]
use crate::c::walk_tree::tests::temp_tree::TempTree;
use std::fs;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

impl TempTree {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("resident-walk-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}
