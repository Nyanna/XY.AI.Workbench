use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use std::fs;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::create_dir;

impl TempIngest {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = temp_dir()
            .join(
                format!(
                    "resident-ingest-{}-{}", std::process::id(), NEXT.fetch_add(1,
                    Ordering::Relaxed)
                ),
            );
        create_dir(&path).unwrap();
        Self(path)
    }
}
