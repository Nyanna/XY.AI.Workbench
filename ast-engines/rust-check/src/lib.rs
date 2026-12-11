mod config;
mod diagnostic;
mod engine;
mod imports;
mod registry;
mod rule;
mod rules;
mod syntax;

pub use crate::diagnostic::Diagnostic;
pub use crate::engine::check_project;
