use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Loads the resource. Runs synchronously inside `LoadTicket::run`.
pub(crate) trait ResourceLoader<H>: Send + Sync {
    fn load(&self) -> Result<H, String>;
}
