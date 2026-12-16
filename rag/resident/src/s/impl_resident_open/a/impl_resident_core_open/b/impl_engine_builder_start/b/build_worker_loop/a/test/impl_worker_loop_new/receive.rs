use std::sync::mpsc;
use std::time::Duration;

pub(crate) fn receive<T>(rx: &mpsc::Receiver<T>) -> T {
    rx.recv_timeout(Duration::from_secs(5)).unwrap()
}
