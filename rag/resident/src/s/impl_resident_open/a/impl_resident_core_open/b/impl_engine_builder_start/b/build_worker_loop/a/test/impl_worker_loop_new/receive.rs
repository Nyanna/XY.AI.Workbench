use std::sync::mpsc::Receiver;
use std::time::Duration;

pub(crate) fn receive<T>(rx: &Receiver<T>) -> T {
    rx.recv_timeout(Duration::from_secs(5)).unwrap()
}
