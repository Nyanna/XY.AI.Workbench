use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct MockBackendMutation {
    pub(crate) data: Mutex<Vec<u8>>,
}
