//! xy.ai.rag - Layered Anytime Retrieval Engine.
//!
//! Used both as a library (`xy_ai_rag::core::...`) and as an on-demand CLI
//! utility (`xyrag`, see `src/bin/xyrag.rs`) with an optional local HTTP server.
pub mod core;
pub mod layers;
mod openapi;
pub mod retrieval;
pub mod server;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
