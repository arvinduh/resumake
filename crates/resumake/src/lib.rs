//! Resumake core résumé compiler and layout telemetry engine.
//!
//! Provides in-process Typst document compilation, Draft-07 JSON Schema
//! generation and validation, and layout telemetry analysis.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod manifest;
pub mod render;
pub mod scaffold;
pub mod schema;
pub mod telemetry;
pub mod templates;
