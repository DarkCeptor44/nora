#![forbid(unsafe_code)]
#![warn(clippy::pedantic, missing_debug_implementations, missing_docs)]

//! # Nora
//!
//! A lightweight, synchronous local version control system engine written in Rust.

pub(crate) mod cas;
pub(crate) mod error;
pub(crate) mod index;
pub(crate) mod objects;
pub(crate) mod repo;
pub(crate) mod status;

pub use crate::{
    error::Error,
    index::{Index, IndexEntry, add_file},
    repo::init_repository,
    status::{RepoStatus, get_status},
};
