use std::thread;
use std::thread::Thread;

pub(crate) struct ThreadWaker(pub(crate) Thread);
