use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::write;
use std::sync::atomic::Ordering::SeqCst;

pub(crate) fn temp_fileProjection(bytes: &[u8]) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, SeqCst);
    let path = temp_dir()
        .join(format!("projection_layer_{}_{}.safetensors", std::process::id(), n));
    write(&path, bytes).unwrap();
    path
}
