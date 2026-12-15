use std::sync::mpsc;
use std::time::Duration;
use std::sync::mpsc::Receiver;

pub(crate) fn receive<T>(rx: &Receiver<T>) -> T {
    rx.recv_timeout(Duration::from_secs(5)).unwrap()
}
