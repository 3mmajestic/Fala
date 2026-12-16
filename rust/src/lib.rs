//! Shared native Rust core for the Fala desktop application and CLI.
//!
//! `media` handles media-tool invocation and conversion; `queue` manages
//! queued jobs, progress, cancellation and local application state.

pub mod media;
pub mod queue;
