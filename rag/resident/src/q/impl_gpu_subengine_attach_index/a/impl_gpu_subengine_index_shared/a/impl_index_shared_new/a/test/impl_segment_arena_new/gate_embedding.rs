use std::sync::Mutex;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

pub(crate) struct GateEmbedding {
    pub(crate) entered: Mutex<Sender<()>>,
    pub(crate) resume: Mutex<Receiver<()>>,
}
