#![forbid(unsafe_code)]
// #![warn(clippy::pedantic, missing_debug_implementations, missing_docs)]

pub(crate) mod cas;
pub mod model;

pub const NORA_PATH_MAIN: &str = ".nora";
pub const NORA_PATH_OBJS: &str = "objects";
