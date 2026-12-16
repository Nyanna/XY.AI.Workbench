use std::fs::write as write_file;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;
use xy_ai_rag::{DeviceSelection, ResidentConfig};
use std::env::temp_dir;
use std::fs::create_dir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::io::ErrorKind::AlreadyExists;
use std::panic::resume_unwind;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::RecvTimeoutError::Disconnected;
use std::sync::mpsc::RecvTimeoutError::Timeout;
use std::sync::mpsc::channel;
use std::thread::spawn;

struct TempTree(PathBuf);

impl TempTree {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let id = NEXT.fetch_add(1, Relaxed);
            let path = temp_dir().join(format!("resident-{}-{id}", std::process::id()));
            match create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == AlreadyExists => continue,
                Err(error) => panic!("cannot create {}: {error}", path.display()),
            }
        }
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}

pub(crate) fn model_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small")
}

pub(crate) fn config(index_dir: &Path, devices: DeviceSelection) -> ResidentConfig {
    let mut config = ResidentConfig::new(model_dir(), index_dir);
    config.devices = devices;
    config.workers = Some(2);
    config.indexes.push("docs".to_owned());
    config
}

pub(crate) fn write(root: &Path, relative: &str, content: impl AsRef<[u8]>) -> PathBuf {
    let path = root.join(relative);
    create_dir_all(path.parent().unwrap()).unwrap();
    write_file(&path, content).unwrap();
    path
}

pub(crate) fn watchdog(test: impl FnOnce(&Path) + Send + 'static) {
    let tree = TempTree::new();
    let path = tree.0.clone();
    let timeout = Duration::from_secs(180);
    let (done, completion) = channel();
    let worker = spawn(move || {
        test(&path);
        done.send(()).ok();
    });
    match completion.recv_timeout(timeout) {
        Ok(()) | Err(Disconnected) => {
            if let Err(panic) = worker.join() {
                resume_unwind(panic);
            }
        }
        Err(Timeout) => panic!("Resident test timed out after {timeout:?}"),
    }
}
